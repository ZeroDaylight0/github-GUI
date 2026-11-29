//! Hosting API: pull requests, issues, CI runs, releases and repositories.
//!
//! GitHub and GitHub Enterprise are fully supported; Gitea and Forgejo share most of the
//! GitHub REST shape, so pull requests, issues and releases work there too.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::State;

use crate::accounts::{self, Account, Accounts, Provider};
use crate::error::{Error, Result};
use crate::git::credentials::{self, GitEnv};
use crate::git::{remote, repo, sync};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HostedRepo {
    pub provider: Provider,
    pub host: String,
    pub owner: String,
    pub name: String,
    pub web_url: String,
    /// Login of the account Grafit will use for this host, if any.
    pub account: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Label {
    pub name: String,
    pub color: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PullRequest {
    pub number: u64,
    pub title: String,
    pub author: String,
    pub state: String,
    pub draft: bool,
    pub head: String,
    pub base: String,
    pub updated_at: String,
    pub url: String,
    pub labels: Vec<Label>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Issue {
    pub number: u64,
    pub title: String,
    pub author: String,
    pub state: String,
    pub comments: u64,
    pub updated_at: String,
    pub url: String,
    pub labels: Vec<Label>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkflowRun {
    pub id: u64,
    pub name: String,
    pub title: String,
    pub branch: String,
    pub event: String,
    pub status: String,
    pub conclusion: Option<String>,
    pub sha: String,
    pub created_at: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Release {
    pub tag: String,
    pub name: String,
    pub draft: bool,
    pub prerelease: bool,
    pub published_at: Option<String>,
    pub url: String,
    pub assets: u64,
    pub downloads: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemoteRepoSummary {
    pub full_name: String,
    pub description: Option<String>,
    pub private: bool,
    pub clone_url: String,
    pub updated_at: String,
    pub stars: u64,
}

/// What is needed to talk to one repository's API.
struct Target {
    provider: Provider,
    api: String,
    owner: String,
    name: String,
    token: Option<String>,
    account: Option<Account>,
    host: String,
    web_url: String,
}

pub fn api_base(provider: Provider, host: &str) -> String {
    match provider {
        Provider::Github if host == "github.com" => "https://api.github.com".into(),
        Provider::Github => format!("https://{host}/api/v3"),
        Provider::Gitlab => format!("https://{host}/api/v4"),
        Provider::Gitea => format!("https://{host}/api/v1"),
    }
}

/// Picks the account for a host: the default one if it matches, else the first match.
pub fn account_for(list: &[Account], host: &str) -> Option<Account> {
    let host = accounts::normalize_host(host);
    list.iter()
        .filter(|a| a.host == host)
        .max_by_key(|a| a.is_default)
        .cloned()
}

fn guess_provider(host: &str) -> Provider {
    if host == "github.com" || host.contains("github") {
        Provider::Github
    } else if host.contains("gitlab") {
        Provider::Gitlab
    } else if host.contains("gitea") || host.contains("forgejo") || host == "codeberg.org" {
        Provider::Gitea
    } else {
        Provider::Github
    }
}

fn target(state: &Accounts, path: &Path) -> Result<Target> {
    let remotes = repo::remotes(path)?;
    let chosen = sync::current_remote(path)?;
    let url = remotes
        .iter()
        .find(|r| Some(&r.name) == chosen.as_ref())
        .or(remotes.first())
        .map(|r| r.url.clone())
        .ok_or_else(|| {
            Error::Other("This repository has no remote on a hosting service.".into())
        })?;
    let parsed = remote::parse(&url)
        .ok_or_else(|| Error::Other(format!("Not a hosted repository: {url}")))?;
    let list = state.0.lock().map(|l| l.clone()).unwrap_or_default();
    let account = account_for(&list, &parsed.host);
    let provider = account
        .as_ref()
        .map(|a| a.provider)
        .unwrap_or_else(|| guess_provider(&parsed.host));
    let token = account.as_ref().and_then(|a| accounts::token(&a.id).ok());
    Ok(Target {
        provider,
        api: api_base(provider, &parsed.host),
        owner: parsed.owner.clone(),
        name: parsed.name.clone(),
        token,
        account,
        host: parsed.host.clone(),
        web_url: parsed.web_url(),
    })
}

fn client() -> Result<reqwest::Client> {
    crate::net::client(25)
}

fn authed(
    req: reqwest::RequestBuilder,
    provider: Provider,
    token: Option<&str>,
) -> reqwest::RequestBuilder {
    let req = req.header("Accept", "application/vnd.github+json");
    match (provider, token) {
        (_, None) => req,
        (Provider::Github, Some(t)) => req
            .bearer_auth(t)
            .header("X-GitHub-Api-Version", "2022-11-28"),
        (Provider::Gitlab, Some(t)) => req.header("PRIVATE-TOKEN", t),
        (Provider::Gitea, Some(t)) => req.header("Authorization", format!("token {t}")),
    }
}

async fn check(resp: reqwest::Response, host: &str) -> Result<Value> {
    let status = resp.status();
    if status.is_success() {
        return resp.json().await.map_err(|e| Error::Other(e.to_string()));
    }
    let body: Value = resp.json().await.unwrap_or(Value::Null);
    let msg = body["message"].as_str().unwrap_or("").to_string();
    let hint = match status.as_u16() {
        401 => "The token was rejected. Sign in again in Settings → Accounts.".to_string(),
        403 if msg.to_ascii_lowercase().contains("rate limit") => {
            "The API rate limit was reached. Add an account to get a much higher limit.".to_string()
        }
        403 => format!("Access denied by {host}. The token may lack the needed scope. {msg}"),
        404 => {
            format!("Not found on {host}. For a private repository, add an account with access.")
        }
        422 => format!(
            "{host} rejected the request: {}",
            validation(&body).unwrap_or(msg)
        ),
        _ => format!("{host} answered {status}. {msg}"),
    };
    Err(Error::Other(hint.trim().to_string()))
}

fn validation(body: &Value) -> Option<String> {
    let errs = body["errors"].as_array()?;
    let parts: Vec<String> = errs
        .iter()
        .filter_map(|e| {
            e["message"]
                .as_str()
                .map(str::to_string)
                .or_else(|| e["code"].as_str().map(str::to_string))
        })
        .collect();
    (!parts.is_empty()).then(|| parts.join("; "))
}

async fn get(t: &Target, path: &str) -> Result<Value> {
    let url = format!("{}{}", t.api, path);
    let resp = authed(client()?.get(&url), t.provider, t.token.as_deref())
        .send()
        .await
        .map_err(|e| Error::Other(format!("Could not reach {}: {e}", t.host)))?;
    check(resp, &t.host).await
}

fn s(v: &Value) -> String {
    v.as_str().unwrap_or("").to_string()
}

fn labels(v: &Value) -> Vec<Label> {
    v.as_array()
        .map(|a| {
            a.iter()
                .map(|l| Label {
                    name: s(&l["name"]),
                    color: s(&l["color"]),
                })
                .collect()
        })
        .unwrap_or_default()
}

fn login(v: &Value) -> String {
    v["login"]
        .as_str()
        .or(v["username"].as_str())
        .unwrap_or("")
        .to_string()
}

pub fn parse_pulls(v: &Value) -> Vec<PullRequest> {
    v.as_array()
        .map(|a| {
            a.iter()
                .map(|p| PullRequest {
                    number: p["number"].as_u64().unwrap_or(0),
                    title: s(&p["title"]),
                    author: login(&p["user"]),
                    state: if p["merged_at"].is_string() || p["merged"].as_bool() == Some(true) {
                        "merged".into()
                    } else {
                        s(&p["state"])
                    },
                    draft: p["draft"].as_bool().unwrap_or(false),
                    head: s(&p["head"]["ref"]),
                    base: s(&p["base"]["ref"]),
                    updated_at: s(&p["updated_at"]),
                    url: s(&p["html_url"]),
                    labels: labels(&p["labels"]),
                })
                .collect()
        })
        .unwrap_or_default()
}

pub fn parse_issues(v: &Value) -> Vec<Issue> {
    v.as_array()
        .map(|a| {
            a.iter()
                // The issues endpoint also returns pull requests; those have their own view.
                .filter(|i| i.get("pull_request").is_none_or(Value::is_null))
                .map(|i| Issue {
                    number: i["number"].as_u64().unwrap_or(0),
                    title: s(&i["title"]),
                    author: login(&i["user"]),
                    state: s(&i["state"]),
                    comments: i["comments"].as_u64().unwrap_or(0),
                    updated_at: s(&i["updated_at"]),
                    url: s(&i["html_url"]),
                    labels: labels(&i["labels"]),
                })
                .collect()
        })
        .unwrap_or_default()
}

fn state_param(state: &str) -> &'static str {
    match state {
        "closed" => "closed",
        "all" => "all",
        _ => "open",
    }
}

#[tauri::command]
pub fn hosting_repo(state: State<'_, Accounts>, path: PathBuf) -> Result<HostedRepo> {
    let t = target(&state, &path)?;
    Ok(HostedRepo {
        provider: t.provider,
        host: t.host,
        owner: t.owner,
        name: t.name,
        web_url: t.web_url,
        account: t.account.map(|a| a.login),
    })
}

#[tauri::command]
pub async fn hosting_pulls(
    state: State<'_, Accounts>,
    path: PathBuf,
    filter: String,
) -> Result<Vec<PullRequest>> {
    let t = target(&state, &path)?;
    if t.provider == Provider::Gitlab {
        return gitlab_pulls(&t, &filter).await;
    }
    let v = get(
        &t,
        &format!(
            "/repos/{}/{}/pulls?state={}&per_page=50&sort=updated&direction=desc",
            t.owner,
            t.name,
            state_param(&filter)
        ),
    )
    .await?;
    Ok(parse_pulls(&v))
}

#[tauri::command]
pub async fn hosting_issues(
    state: State<'_, Accounts>,
    path: PathBuf,
    filter: String,
) -> Result<Vec<Issue>> {
    let t = target(&state, &path)?;
    if t.provider == Provider::Gitlab {
        return gitlab_issues(&t, &filter).await;
    }
    let extra = if t.provider == Provider::Gitea {
        "&type=issues"
    } else {
        ""
    };
    let v = get(
        &t,
        &format!(
            "/repos/{}/{}/issues?state={}&per_page=50&sort=updated{extra}",
            t.owner,
            t.name,
            state_param(&filter)
        ),
    )
    .await?;
    Ok(parse_issues(&v))
}

#[tauri::command]
pub async fn hosting_runs(state: State<'_, Accounts>, path: PathBuf) -> Result<Vec<WorkflowRun>> {
    let t = target(&state, &path)?;
    if t.provider == Provider::Gitlab {
        return gitlab_pipelines(&t).await;
    }
    if t.provider != Provider::Github {
        return Err(Error::Other(
            "CI status is available for GitHub Actions so far.".into(),
        ));
    }
    let v = get(
        &t,
        &format!("/repos/{}/{}/actions/runs?per_page=30", t.owner, t.name),
    )
    .await?;
    Ok(v["workflow_runs"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|r| WorkflowRun {
                    id: r["id"].as_u64().unwrap_or(0),
                    name: s(&r["name"]),
                    title: r["display_title"]
                        .as_str()
                        .map(str::to_string)
                        .unwrap_or_else(|| s(&r["head_commit"]["message"])),
                    branch: s(&r["head_branch"]),
                    event: s(&r["event"]),
                    status: s(&r["status"]),
                    conclusion: r["conclusion"].as_str().map(str::to_string),
                    sha: s(&r["head_sha"]).chars().take(7).collect(),
                    created_at: s(&r["created_at"]),
                    url: s(&r["html_url"]),
                })
                .collect()
        })
        .unwrap_or_default())
}

#[tauri::command]
pub async fn hosting_releases(state: State<'_, Accounts>, path: PathBuf) -> Result<Vec<Release>> {
    let t = target(&state, &path)?;
    if t.provider == Provider::Gitlab {
        return gitlab_releases(&t).await;
    }
    let v = get(
        &t,
        &format!("/repos/{}/{}/releases?per_page=30", t.owner, t.name),
    )
    .await?;
    Ok(v.as_array()
        .map(|a| {
            a.iter()
                .map(|r| {
                    let assets = r["assets"].as_array();
                    Release {
                        tag: s(&r["tag_name"]),
                        name: r["name"]
                            .as_str()
                            .filter(|n| !n.is_empty())
                            .map(str::to_string)
                            .unwrap_or_else(|| s(&r["tag_name"])),
                        draft: r["draft"].as_bool().unwrap_or(false),
                        prerelease: r["prerelease"].as_bool().unwrap_or(false),
                        published_at: r["published_at"].as_str().map(str::to_string),
                        url: s(&r["html_url"]),
                        assets: assets.map(|a| a.len() as u64).unwrap_or(0),
                        downloads: assets
                            .map(|a| {
                                a.iter()
                                    .map(|x| x["download_count"].as_u64().unwrap_or(0))
                                    .sum()
                            })
                            .unwrap_or(0),
                    }
                })
                .collect()
        })
        .unwrap_or_default())
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewPull {
    pub title: String,
    pub body: Option<String>,
    pub head: String,
    pub base: String,
    pub draft: bool,
}

#[tauri::command]
pub async fn hosting_create_pull(
    state: State<'_, Accounts>,
    path: PathBuf,
    pull: NewPull,
) -> Result<String> {
    let t = target(&state, &path)?;
    if t.token.is_none() {
        return Err(Error::Other(format!(
            "Add an account for {} to open pull requests.",
            t.host
        )));
    }
    if pull.title.trim().is_empty() {
        return Err(Error::Other("Title is empty".into()));
    }
    if t.provider == Provider::Gitlab {
        return gitlab_create_mr(&t, &pull).await;
    }
    let body = serde_json::json!({
        "title": pull.title.trim(),
        "body": pull.body.unwrap_or_default(),
        "head": pull.head,
        "base": pull.base,
        "draft": pull.draft,
    });
    let url = format!("{}/repos/{}/{}/pulls", t.api, t.owner, t.name);
    let resp = authed(client()?.post(&url), t.provider, t.token.as_deref())
        .json(&body)
        .send()
        .await
        .map_err(|e| Error::Other(format!("Could not reach {}: {e}", t.host)))?;
    let v = check(resp, &t.host).await?;
    Ok(s(&v["html_url"]))
}

fn account_by_id(state: &Accounts, id: &str) -> Result<(Account, String)> {
    let list = state.0.lock().map(|l| l.clone()).unwrap_or_default();
    let account = list
        .into_iter()
        .find(|a| a.id == id)
        .ok_or_else(|| Error::Other("Account not found".into()))?;
    let token = accounts::token(&account.id)?;
    Ok((account, token))
}

#[tauri::command]
pub async fn hosting_user_repos(
    state: State<'_, Accounts>,
    account_id: String,
) -> Result<Vec<RemoteRepoSummary>> {
    let (a, token) = account_by_id(&state, &account_id)?;
    let api = api_base(a.provider, &a.host);
    let path = match a.provider {
        Provider::Github => {
            "/user/repos?per_page=100&sort=updated&affiliation=owner,collaborator,organization_member"
        }
        Provider::Gitea => "/user/repos?limit=50",
        Provider::Gitlab => "/projects?membership=true&per_page=100&order_by=last_activity_at",
    };
    let resp = authed(
        client()?.get(format!("{api}{path}")),
        a.provider,
        Some(&token),
    )
    .send()
    .await
    .map_err(|e| Error::Other(format!("Could not reach {}: {e}", a.host)))?;
    let v = check(resp, &a.host).await?;
    Ok(v.as_array()
        .map(|arr| {
            arr.iter()
                .map(|r| match a.provider {
                    Provider::Gitlab => RemoteRepoSummary {
                        full_name: s(&r["path_with_namespace"]),
                        description: r["description"].as_str().map(str::to_string),
                        private: r["visibility"].as_str() != Some("public"),
                        clone_url: s(&r["http_url_to_repo"]),
                        updated_at: s(&r["last_activity_at"]),
                        stars: r["star_count"].as_u64().unwrap_or(0),
                    },
                    _ => RemoteRepoSummary {
                        full_name: s(&r["full_name"]),
                        description: r["description"]
                            .as_str()
                            .filter(|d| !d.is_empty())
                            .map(str::to_string),
                        private: r["private"].as_bool().unwrap_or(false),
                        clone_url: s(&r["clone_url"]),
                        updated_at: s(&r["updated_at"]),
                        stars: r["stargazers_count"]
                            .as_u64()
                            .or(r["stars_count"].as_u64())
                            .unwrap_or(0),
                    },
                })
                .collect()
        })
        .unwrap_or_default())
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewRepo {
    pub name: String,
    pub description: Option<String>,
    pub private: bool,
    /// Create under this organization instead of the personal account.
    pub org: Option<String>,
}

/// Creates a repository on the host, adds it as `origin` and pushes the current branch.
#[tauri::command]
pub async fn hosting_publish(
    state: State<'_, Accounts>,
    path: PathBuf,
    account_id: String,
    repo: NewRepo,
) -> Result<String> {
    let (a, token) = account_by_id(&state, &account_id)?;
    let name = repo.name.trim().to_string();
    if name.is_empty() || name.contains(['/', ' ', '\\']) {
        return Err(Error::Other(format!("Invalid repository name: {name}")));
    }
    let api = api_base(a.provider, &a.host);
    let org = repo.org.filter(|o| !o.trim().is_empty());
    let (url, body) = match a.provider {
        Provider::Gitlab => (
            format!("{api}/projects"),
            serde_json::json!({
                "name": name,
                "description": repo.description.unwrap_or_default(),
                "visibility": if repo.private { "private" } else { "public" },
            }),
        ),
        _ => (
            match &org {
                Some(o) => format!("{api}/orgs/{o}/repos"),
                None => format!("{api}/user/repos"),
            },
            serde_json::json!({
                "name": name,
                "description": repo.description.unwrap_or_default(),
                "private": repo.private,
            }),
        ),
    };
    let resp = authed(client()?.post(&url), a.provider, Some(&token))
        .json(&body)
        .send()
        .await
        .map_err(|e| Error::Other(format!("Could not reach {}: {e}", a.host)))?;
    let v = check(resp, &a.host).await?;
    let clone_url = v["clone_url"]
        .as_str()
        .or(v["http_url_to_repo"].as_str())
        .unwrap_or("")
        .to_string();
    let web = v["html_url"]
        .as_str()
        .or(v["web_url"].as_str())
        .unwrap_or("")
        .to_string();
    if clone_url.is_empty() {
        return Err(Error::Other("The server did not return a clone URL".into()));
    }
    let p = path.clone();
    let envs = GitEnv::new(crate::net::git_env()).with_credentials(
        &a.host,
        &a.login,
        &token,
        credentials::uses_for(&p),
    );
    tauri::async_runtime::spawn_blocking(move || -> Result<()> {
        let has_origin = repo::remotes(&p)?.iter().any(|r| r.name == "origin");
        if has_origin {
            crate::git::runner::run(&p, &["remote", "set-url", "origin", &clone_url])?;
        } else {
            crate::git::ops::remote_add(&p, "origin", &clone_url)?;
        }
        let has_commit =
            crate::git::runner::run_raw(&p, &["rev-parse", "--verify", "--quiet", "HEAD"])?
                .status
                .success();
        if has_commit {
            sync::push(&p, false, false, &envs)?;
        }
        Ok(())
    })
    .await
    .map_err(|e| Error::Other(e.to_string()))??;
    Ok(web)
}

// ---- Sending JSON ---------------------------------------------------------------

async fn send(
    t: &Target,
    method: reqwest::Method,
    path: &str,
    body: Option<Value>,
) -> Result<Value> {
    if t.token.is_none() {
        return Err(Error::Other(format!(
            "Add an account for {} first.",
            t.host
        )));
    }
    let url = format!("{}{}", t.api, path);
    let mut req = authed(
        client()?.request(method, &url),
        t.provider,
        t.token.as_deref(),
    );
    if let Some(b) = body {
        req = req.json(&b);
    }
    let resp = req
        .send()
        .await
        .map_err(|e| Error::Other(format!("Could not reach {}: {e}", t.host)))?;
    if resp.status() == reqwest::StatusCode::NO_CONTENT {
        return Ok(Value::Null);
    }
    check(resp, &t.host).await
}

// ---- GitLab ------------------------------------------------------------------------

fn gl_project(t: &Target) -> String {
    format!("{}%2F{}", t.owner.replace('/', "%2F"), t.name)
}

fn gl_labels(v: &Value) -> Vec<Label> {
    v.as_array()
        .map(|a| {
            a.iter()
                .filter_map(|l| l.as_str())
                .map(|n| Label {
                    name: n.to_string(),
                    color: "6e49cb".into(),
                })
                .collect()
        })
        .unwrap_or_default()
}

fn gl_state(filter: &str) -> &'static str {
    match filter {
        "closed" => "closed",
        "all" => "all",
        _ => "opened",
    }
}

pub fn parse_gitlab_mrs(v: &Value) -> Vec<PullRequest> {
    v.as_array()
        .map(|a| {
            a.iter()
                .map(|m| PullRequest {
                    number: m["iid"].as_u64().unwrap_or(0),
                    title: s(&m["title"]),
                    author: s(&m["author"]["username"]),
                    state: match m["state"].as_str() {
                        Some("opened") => "open".into(),
                        Some(other) => other.to_string(),
                        None => String::new(),
                    },
                    draft: m["draft"]
                        .as_bool()
                        .or(m["work_in_progress"].as_bool())
                        .unwrap_or(false),
                    head: s(&m["source_branch"]),
                    base: s(&m["target_branch"]),
                    updated_at: s(&m["updated_at"]),
                    url: s(&m["web_url"]),
                    labels: gl_labels(&m["labels"]),
                })
                .collect()
        })
        .unwrap_or_default()
}

async fn gitlab_pulls(t: &Target, filter: &str) -> Result<Vec<PullRequest>> {
    // "closed" in Grafit means everything that is not open: closed and merged.
    let st = if filter == "closed" {
        "all"
    } else {
        gl_state(filter)
    };
    let v = get(
        t,
        &format!(
            "/projects/{}/merge_requests?state={st}&per_page=50&order_by=updated_at",
            gl_project(t)
        ),
    )
    .await?;
    let mut list = parse_gitlab_mrs(&v);
    if filter == "closed" {
        list.retain(|p| p.state != "open");
    }
    Ok(list)
}

async fn gitlab_issues(t: &Target, filter: &str) -> Result<Vec<Issue>> {
    let v = get(
        t,
        &format!(
            "/projects/{}/issues?state={}&per_page=50&order_by=updated_at",
            gl_project(t),
            gl_state(filter)
        ),
    )
    .await?;
    Ok(v.as_array()
        .map(|a| {
            a.iter()
                .map(|i| Issue {
                    number: i["iid"].as_u64().unwrap_or(0),
                    title: s(&i["title"]),
                    author: s(&i["author"]["username"]),
                    state: if i["state"].as_str() == Some("opened") {
                        "open".into()
                    } else {
                        s(&i["state"])
                    },
                    comments: i["user_notes_count"].as_u64().unwrap_or(0),
                    updated_at: s(&i["updated_at"]),
                    url: s(&i["web_url"]),
                    labels: gl_labels(&i["labels"]),
                })
                .collect()
        })
        .unwrap_or_default())
}

async fn gitlab_pipelines(t: &Target) -> Result<Vec<WorkflowRun>> {
    let v = get(
        t,
        &format!("/projects/{}/pipelines?per_page=30", gl_project(t)),
    )
    .await?;
    Ok(v.as_array()
        .map(|a| {
            a.iter()
                .map(|p| {
                    let st = s(&p["status"]);
                    let done = matches!(st.as_str(), "success" | "failed" | "canceled" | "skipped");
                    WorkflowRun {
                        id: p["id"].as_u64().unwrap_or(0),
                        name: "Pipeline".into(),
                        title: format!(
                            "Pipeline #{}",
                            p["iid"].as_u64().or(p["id"].as_u64()).unwrap_or(0)
                        ),
                        branch: s(&p["ref"]),
                        event: s(&p["source"]),
                        status: if done {
                            "completed".into()
                        } else {
                            "in_progress".into()
                        },
                        conclusion: done.then(|| match st.as_str() {
                            "failed" => "failure".to_string(),
                            "canceled" => "cancelled".to_string(),
                            other => other.to_string(),
                        }),
                        sha: s(&p["sha"]).chars().take(7).collect(),
                        created_at: s(&p["created_at"]),
                        url: s(&p["web_url"]),
                    }
                })
                .collect()
        })
        .unwrap_or_default())
}

async fn gitlab_releases(t: &Target) -> Result<Vec<Release>> {
    let v = get(
        t,
        &format!("/projects/{}/releases?per_page=30", gl_project(t)),
    )
    .await?;
    Ok(v.as_array()
        .map(|a| {
            a.iter()
                .map(|r| Release {
                    tag: s(&r["tag_name"]),
                    name: r["name"]
                        .as_str()
                        .filter(|n| !n.is_empty())
                        .map(str::to_string)
                        .unwrap_or_else(|| s(&r["tag_name"])),
                    draft: false,
                    prerelease: r["upcoming_release"].as_bool().unwrap_or(false),
                    published_at: r["released_at"].as_str().map(str::to_string),
                    url: s(&r["_links"]["self"]),
                    assets: r["assets"]["count"].as_u64().unwrap_or(0),
                    downloads: 0,
                })
                .collect()
        })
        .unwrap_or_default())
}

async fn gitlab_create_mr(t: &Target, pull: &NewPull) -> Result<String> {
    let title = if pull.draft {
        format!("Draft: {}", pull.title.trim())
    } else {
        pull.title.trim().to_string()
    };
    let body = serde_json::json!({
        "source_branch": pull.head,
        "target_branch": pull.base,
        "title": title,
        "description": pull.body.clone().unwrap_or_default(),
    });
    let v = send(
        t,
        reqwest::Method::POST,
        &format!("/projects/{}/merge_requests", gl_project(t)),
        Some(body),
    )
    .await?;
    Ok(s(&v["web_url"]))
}

// ---- Pull request details, reviews and merging ------------------------------------

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PullFile {
    pub path: String,
    pub status: String,
    pub additions: u64,
    pub deletions: u64,
    pub patch: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PullDetail {
    pub number: u64,
    pub title: String,
    pub body: String,
    pub author: String,
    pub state: String,
    pub draft: bool,
    pub head: String,
    pub base: String,
    pub url: String,
    pub mergeable: Option<bool>,
    pub files: Vec<PullFile>,
}

#[tauri::command]
pub async fn hosting_pull_detail(
    state: State<'_, Accounts>,
    path: PathBuf,
    number: u64,
) -> Result<PullDetail> {
    let t = target(&state, &path)?;
    if t.provider == Provider::Gitlab {
        let base = format!("/projects/{}/merge_requests/{number}", gl_project(&t));
        let m = get(&t, &base).await?;
        let ch = get(&t, &format!("{base}/changes")).await?;
        let mr = parse_gitlab_mrs(&Value::Array(vec![m.clone()]))
            .pop()
            .ok_or_else(|| Error::Other("Not found".into()))?;
        let files = ch["changes"]
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|c| {
                        let diff = s(&c["diff"]);
                        PullFile {
                            path: s(&c["new_path"]),
                            status: if c["new_file"].as_bool() == Some(true) {
                                "added".into()
                            } else if c["deleted_file"].as_bool() == Some(true) {
                                "removed".into()
                            } else {
                                "modified".into()
                            },
                            additions: diff.lines().filter(|l| l.starts_with('+')).count() as u64,
                            deletions: diff.lines().filter(|l| l.starts_with('-')).count() as u64,
                            patch: Some(diff),
                        }
                    })
                    .collect()
            })
            .unwrap_or_default();
        return Ok(PullDetail {
            number,
            title: mr.title,
            body: s(&m["description"]),
            author: mr.author,
            state: mr.state,
            draft: mr.draft,
            head: mr.head,
            base: mr.base,
            url: mr.url,
            mergeable: m["merge_status"].as_str().map(|st| st == "can_be_merged"),
            files,
        });
    }
    let base = format!("/repos/{}/{}/pulls/{number}", t.owner, t.name);
    let p = get(&t, &base).await?;
    let f = get(&t, &format!("{base}/files?per_page=100")).await?;
    let pr = parse_pulls(&Value::Array(vec![p.clone()]))
        .pop()
        .ok_or_else(|| Error::Other("Not found".into()))?;
    let files = f
        .as_array()
        .map(|a| {
            a.iter()
                .map(|x| PullFile {
                    path: s(&x["filename"]),
                    status: s(&x["status"]),
                    additions: x["additions"].as_u64().unwrap_or(0),
                    deletions: x["deletions"].as_u64().unwrap_or(0),
                    patch: x["patch"].as_str().map(str::to_string),
                })
                .collect()
        })
        .unwrap_or_default();
    Ok(PullDetail {
        number,
        title: pr.title,
        body: s(&p["body"]),
        author: pr.author,
        state: pr.state,
        draft: pr.draft,
        head: pr.head,
        base: pr.base,
        url: pr.url,
        mergeable: p["mergeable"].as_bool(),
        files,
    })
}

/// event: "approve", "request_changes" or "comment".
#[tauri::command]
pub async fn hosting_review(
    state: State<'_, Accounts>,
    path: PathBuf,
    number: u64,
    event: String,
    body: String,
) -> Result<()> {
    let t = target(&state, &path)?;
    if !["approve", "request_changes", "comment"].contains(&event.as_str()) {
        return Err(Error::Other(format!("Unknown review action: {event}")));
    }
    if event != "approve" && body.trim().is_empty() {
        return Err(Error::Other("Write a comment first".into()));
    }
    if t.provider == Provider::Gitlab {
        let base = format!("/projects/{}/merge_requests/{number}", gl_project(&t));
        if event == "approve" {
            send(&t, reqwest::Method::POST, &format!("{base}/approve"), None).await?;
        }
        if !body.trim().is_empty() {
            send(
                &t,
                reqwest::Method::POST,
                &format!("{base}/notes"),
                Some(serde_json::json!({ "body": body.trim() })),
            )
            .await?;
        }
        return Ok(());
    }
    let ev = match event.as_str() {
        "approve" => "APPROVE",
        "request_changes" => "REQUEST_CHANGES",
        _ => "COMMENT",
    };
    send(
        &t,
        reqwest::Method::POST,
        &format!("/repos/{}/{}/pulls/{number}/reviews", t.owner, t.name),
        Some(serde_json::json!({ "event": ev, "body": body.trim() })),
    )
    .await?;
    Ok(())
}

/// Comments on one line of a pull request diff. `side` is "new" (added or unchanged lines)
/// or "old" (removed lines).
#[tauri::command]
pub async fn hosting_line_comment(
    state: State<'_, Accounts>,
    path: PathBuf,
    number: u64,
    file: String,
    line: u64,
    side: String,
    body: String,
) -> Result<()> {
    let t = target(&state, &path)?;
    if body.trim().is_empty() {
        return Err(Error::Other("Write a comment first".into()));
    }
    let old = side == "old";
    match t.provider {
        Provider::Gitlab => {
            let base = format!("/projects/{}/merge_requests/{number}", gl_project(&t));
            let mr = get(&t, &base).await?;
            let refs = &mr["diff_refs"];
            let mut position = serde_json::json!({
                "position_type": "text",
                "base_sha": refs["base_sha"],
                "start_sha": refs["start_sha"],
                "head_sha": refs["head_sha"],
                "new_path": file,
                "old_path": file,
            });
            position[if old { "old_line" } else { "new_line" }] = serde_json::json!(line);
            send(
                &t,
                reqwest::Method::POST,
                &format!("{base}/discussions"),
                Some(serde_json::json!({ "body": body.trim(), "position": position })),
            )
            .await?;
        }
        Provider::Gitea => {
            let key = if old { "old_position" } else { "new_position" };
            send(
                &t,
                reqwest::Method::POST,
                &format!("/repos/{}/{}/pulls/{number}/reviews", t.owner, t.name),
                Some(serde_json::json!({ "event": "COMMENT", "body": "", "comments": [{ "path": file, "body": body.trim(), key: line }] })),
            )
            .await?;
        }
        Provider::Github => {
            let pr = get(&t, &format!("/repos/{}/{}/pulls/{number}", t.owner, t.name)).await?;
            let sha = s(&pr["head"]["sha"]);
            send(
                &t,
                reqwest::Method::POST,
                &format!("/repos/{}/{}/pulls/{number}/comments", t.owner, t.name),
                Some(serde_json::json!({
                    "body": body.trim(),
                    "commit_id": sha,
                    "path": file,
                    "line": line,
                    "side": if old { "LEFT" } else { "RIGHT" },
                })),
            )
            .await?;
        }
    }
    Ok(())
}

/// method: "merge", "squash" or "rebase".
#[tauri::command]
pub async fn hosting_merge(
    state: State<'_, Accounts>,
    path: PathBuf,
    number: u64,
    method: String,
) -> Result<()> {
    let t = target(&state, &path)?;
    if !["merge", "squash", "rebase"].contains(&method.as_str()) {
        return Err(Error::Other(format!("Unknown merge method: {method}")));
    }
    if t.provider == Provider::Gitlab {
        send(
            &t,
            reqwest::Method::PUT,
            &format!("/projects/{}/merge_requests/{number}/merge", gl_project(&t)),
            Some(serde_json::json!({ "squash": method == "squash" })),
        )
        .await?;
        return Ok(());
    }
    let key = if t.provider == Provider::Gitea {
        "Do"
    } else {
        "merge_method"
    };
    let verb = if t.provider == Provider::Gitea {
        reqwest::Method::POST
    } else {
        reqwest::Method::PUT
    };
    send(
        &t,
        verb,
        &format!("/repos/{}/{}/pulls/{number}/merge", t.owner, t.name),
        Some(serde_json::json!({ key: method })),
    )
    .await?;
    Ok(())
}

/// Adds an SSH public key to the account, so pushing over SSH works.
#[tauri::command]
pub async fn hosting_add_ssh_key(
    state: State<'_, Accounts>,
    account_id: String,
    title: String,
    key: String,
) -> Result<()> {
    let (a, token) = account_by_id(&state, &account_id)?;
    let api = api_base(a.provider, &a.host);
    let resp = authed(
        client()?.post(format!("{api}/user/keys")),
        a.provider,
        Some(&token),
    )
    .json(&serde_json::json!({ "title": title.trim(), "key": key.trim() }))
    .send()
    .await
    .map_err(|e| Error::Other(format!("Could not reach {}: {e}", a.host)))?;
    check(resp, &a.host).await.map_err(|e| {
        let msg = e.to_string();
        if msg.contains("scope") || msg.contains("Access denied") {
            Error::Other(format!("{msg}\\nSign in again in the browser: the sign-in asks for permission to add SSH keys."))
        } else {
            Error::Other(msg)
        }
    })?;
    Ok(())
}

/// Credentials for git network commands in `path`, from the account matching its remote host.
pub fn git_env(state: &Accounts, path: &Path) -> GitEnv {
    let Ok(remotes) = repo::remotes(path) else {
        return GitEnv::default();
    };
    let chosen = sync::current_remote(path).ok().flatten();
    let Some(url) = remotes
        .iter()
        .find(|r| Some(&r.name) == chosen.as_ref())
        .or(remotes.first())
        .map(|r| r.url.clone())
    else {
        return GitEnv::new(crate::net::git_env());
    };
    with_auth(state, &url, credentials::uses_for(path))
}

/// Credentials for cloning `url`. A clone may run LFS filters and submodules, so it gets
/// a few more requests than a plain fetch.
pub fn env_for_url(state: &Accounts, url: &str) -> GitEnv {
    with_auth(state, url, 8)
}

fn with_auth(state: &Accounts, url: &str, uses: u32) -> GitEnv {
    let env = GitEnv::new(crate::net::git_env());
    let Some(parsed) = remote::parse(url).filter(|p| p.https) else {
        return env;
    };
    let list = state.0.lock().map(|l| l.clone()).unwrap_or_default();
    let Some(account) = account_for(&list, &parsed.host) else {
        return env;
    };
    match accounts::token(&account.id) {
        Ok(token) => env.with_credentials(&parsed.host, &account.login, &token, uses),
        Err(_) => env,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn api_bases() {
        assert_eq!(
            api_base(Provider::Github, "github.com"),
            "https://api.github.com"
        );
        assert_eq!(
            api_base(Provider::Github, "ghe.corp"),
            "https://ghe.corp/api/v3"
        );
        assert_eq!(
            api_base(Provider::Gitea, "codeberg.org"),
            "https://codeberg.org/api/v1"
        );
    }

    #[test]
    fn picks_default_account_for_host() {
        let mk = |id: &str, host: &str, d: bool| Account {
            id: id.into(),
            provider: Provider::Github,
            host: host.into(),
            login: id.into(),
            name: None,
            is_default: d,
        };
        let list = vec![
            mk("a", "github.com", false),
            mk("b", "github.com", true),
            mk("c", "ghe.corp", false),
        ];
        assert_eq!(account_for(&list, "github.com").unwrap().id, "b");
        assert_eq!(account_for(&list, "GHE.corp").unwrap().id, "c");
        assert!(account_for(&list, "gitlab.com").is_none());
    }

    #[test]
    fn parses_gitlab_merge_requests() {
        let v: Value = serde_json::json!([{
            "iid": 12, "title": "Fix login", "author": {"username": "dev-b"}, "state": "opened", "draft": true,
            "source_branch": "fix/login", "target_branch": "main", "updated_at": "2026-01-01T00:00:00Z",
            "web_url": "https://gitlab.com/a/b/-/merge_requests/12", "labels": ["bug"]
        }]);
        let m = parse_gitlab_mrs(&v);
        assert_eq!(
            (m[0].number, m[0].state.as_str(), m[0].draft),
            (12, "open", true)
        );
        assert_eq!(m[0].labels[0].name, "bug");
    }

    #[test]
    fn parses_api_payloads() {
        let pulls: Value = serde_json::json!([{
            "number": 7, "title": "Add login", "user": {"login": "dev-a"}, "state": "closed",
            "merged_at": "2026-01-01T00:00:00Z", "draft": false, "head": {"ref": "feat"}, "base": {"ref": "main"},
            "updated_at": "2026-01-02T00:00:00Z", "html_url": "https://github.com/a/b/pull/7",
            "labels": [{"name": "ui", "color": "aa00ff"}]
        }]);
        let p = parse_pulls(&pulls);
        assert_eq!(p[0].state, "merged");
        assert_eq!(p[0].labels[0].name, "ui");

        let issues: Value = serde_json::json!([
            {"number": 1, "title": "Bug", "user": {"login": "x"}, "state": "open", "comments": 3,
             "updated_at": "", "html_url": "", "labels": []},
            {"number": 2, "title": "PR", "user": {"login": "x"}, "state": "open", "comments": 0,
             "updated_at": "", "html_url": "", "labels": [], "pull_request": {"url": "u"}}
        ]);
        let i = parse_issues(&issues);
        assert_eq!(i.len(), 1);
        assert_eq!(i[0].comments, 3);
    }
}
