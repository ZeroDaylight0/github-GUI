//! Hosting API: pull requests, issues, CI runs, releases and repositories.
//!
//! Every service is a [`Forge`]: GitHub (and GitHub Enterprise Server), GitLab, Gitea and
//! Forgejo, Bitbucket Data Center and Azure DevOps Server. The Tauri commands below find the
//! repository's service from its remote and call the same trait method for each of them, so
//! adding a provider means adding one module.

mod azure;
mod bitbucket;
pub(crate) mod gitea;
mod github;
mod gitlab;
pub(crate) mod http;
pub(crate) mod jenkins;

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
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
    /// What this service offers, so the UI hides what it cannot show.
    pub features: Features,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Features {
    pub issues: bool,
    pub ci: bool,
    pub releases: bool,
    pub ssh_keys: bool,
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

/// One job (GitHub Actions job, GitLab job, Azure Pipelines log) of a CI run.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RunJob {
    pub id: u64,
    pub name: String,
    pub status: String,
    pub conclusion: Option<String>,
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

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewPull {
    pub title: String,
    pub body: Option<String>,
    pub head: String,
    pub base: String,
    pub draft: bool,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewRepo {
    pub name: String,
    pub description: Option<String>,
    pub private: bool,
    /// Create under this organization (GitHub, Gitea), group (GitLab), project key
    /// (Bitbucket) or `collection/project` (Azure DevOps) instead of the personal space.
    pub org: Option<String>,
}

/// Review action on a pull request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReviewEvent {
    Approve,
    RequestChanges,
    Comment,
}

/// How a pull request is merged.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MergeMethod {
    Merge,
    Squash,
    Rebase,
}

/// What is needed to talk to one repository's API.
pub struct Target {
    pub provider: Provider,
    pub api: String,
    /// Owner in the provider's own terms: GitHub user or org, GitLab group path,
    /// Bitbucket project key, Azure `collection/project`.
    pub owner: String,
    pub name: String,
    pub token: Option<String>,
    pub account: Option<Account>,
    pub host: String,
    pub web_url: String,
}

impl Target {
    pub fn require_token(&self) -> Result<&str> {
        self.token
            .as_deref()
            .ok_or_else(|| Error::Other(format!("Add an account for {} first.", self.host)))
    }
}

pub fn unsupported(what: &str, provider: Provider) -> Error {
    Error::Other(format!("{what} is not available for {}.", provider.label()))
}

/// One hosting service. Methods that a service lacks keep the default, which explains so.
#[allow(async_fn_in_trait)]
pub trait Forge {
    const PROVIDER: Provider;
    const FEATURES: Features;

    /// API root for a server, e.g. `https://api.github.com`.
    fn api_base(&self, host: &str) -> String;
    /// Adds the token the way the service expects it.
    fn auth(&self, req: reqwest::RequestBuilder, token: &str) -> reqwest::RequestBuilder;
    /// Owner as the API expects it, from the owner part of a remote URL.
    fn owner_from_remote(&self, owner: &str) -> String {
        owner.to_string()
    }
    fn web_url(&self, host: &str, owner: &str, name: &str) -> String {
        format!("https://{host}/{owner}/{name}")
    }

    /// Login and display name of the token's user.
    async fn current_user(&self, host: &str, token: &str) -> Result<(String, Option<String>)>;

    async fn pulls(&self, t: &Target, filter: &str) -> Result<Vec<PullRequest>>;
    async fn issues(&self, _t: &Target, _filter: &str) -> Result<Vec<Issue>> {
        Err(unsupported("Issues", Self::PROVIDER))
    }
    async fn runs(&self, _t: &Target) -> Result<Vec<WorkflowRun>> {
        Err(unsupported("CI status", Self::PROVIDER))
    }
    async fn run_jobs(&self, _t: &Target, _run: u64) -> Result<Vec<RunJob>> {
        Err(unsupported("CI logs", Self::PROVIDER))
    }
    async fn job_log(&self, _t: &Target, _run: u64, _job: u64) -> Result<String> {
        Err(unsupported("CI logs", Self::PROVIDER))
    }
    async fn releases(&self, _t: &Target) -> Result<Vec<Release>> {
        Err(unsupported("Releases", Self::PROVIDER))
    }
    async fn create_pull(&self, t: &Target, pull: &NewPull) -> Result<String>;
    async fn pull_detail(&self, t: &Target, number: u64) -> Result<PullDetail>;
    async fn review(&self, t: &Target, number: u64, event: ReviewEvent, body: &str) -> Result<()>;
    async fn line_comment(
        &self,
        t: &Target,
        number: u64,
        file: &str,
        line: u64,
        old: bool,
        body: &str,
    ) -> Result<()>;
    async fn merge(&self, t: &Target, number: u64, method: MergeMethod) -> Result<()>;

    async fn user_repos(&self, a: &Account, token: &str) -> Result<Vec<RemoteRepoSummary>>;
    /// Creates a repository; returns its clone URL and web page.
    async fn create_repo(
        &self,
        a: &Account,
        token: &str,
        repo: &NewRepo,
    ) -> Result<(String, String)>;
    async fn add_ssh_key(
        &self,
        _a: &Account,
        _token: &str,
        _title: &str,
        _key: &str,
    ) -> Result<()> {
        Err(unsupported("Adding SSH keys", Self::PROVIDER))
    }

    // ---- Shared request helpers -------------------------------------------------

    async fn get(&self, t: &Target, path: &str) -> Result<serde_json::Value> {
        let url = format!("{}{}", t.api, path);
        let mut req = http::client()?.get(&url);
        if let Some(tok) = t.token.as_deref() {
            req = self.auth(req, tok);
        }
        let resp = req
            .send()
            .await
            .map_err(|e| http::unreachable(&t.host, e))?;
        http::check(resp, &t.host).await
    }

    async fn send(
        &self,
        t: &Target,
        method: reqwest::Method,
        path: &str,
        body: Option<serde_json::Value>,
    ) -> Result<serde_json::Value> {
        let token = t.require_token()?;
        let url = if path.starts_with("https://") {
            path.to_string()
        } else {
            format!("{}{}", t.api, path)
        };
        let mut req = self.auth(http::client()?.request(method, &url), token);
        if let Some(b) = body {
            req = req.json(&b);
        }
        let resp = req
            .send()
            .await
            .map_err(|e| http::unreachable(&t.host, e))?;
        http::check(resp, &t.host).await
    }

    async fn get_text(&self, t: &Target, path: &str) -> Result<String> {
        let url = format!("{}{}", t.api, path);
        let mut req = http::client()?.get(&url);
        if let Some(tok) = t.token.as_deref() {
            req = self.auth(req, tok);
        }
        let resp = req
            .send()
            .await
            .map_err(|e| http::unreachable(&t.host, e))?;
        http::check_text(resp, &t.host).await
    }

    /// Request with an account's token, outside any one repository.
    async fn account_request(
        &self,
        a: &Account,
        token: &str,
        method: reqwest::Method,
        url: &str,
        body: Option<serde_json::Value>,
    ) -> Result<serde_json::Value> {
        let mut req = self.auth(http::client()?.request(method, url), token);
        if let Some(b) = body {
            req = req.json(&b);
        }
        let resp = req
            .send()
            .await
            .map_err(|e| http::unreachable(&a.host, e))?;
        http::check(resp, &a.host).await
    }
}

/// Runs `$body` with `$f` bound to the [`Forge`] for `$provider`.
macro_rules! with_forge {
    ($provider:expr, $f:ident => $body:expr) => {
        match $provider {
            Provider::Github => {
                let $f = &github::GitHub;
                $body
            }
            Provider::Gitlab => {
                let $f = &gitlab::GitLab;
                $body
            }
            Provider::Gitea => {
                let $f = &gitea::Gitea;
                $body
            }
            Provider::Bitbucket => {
                let $f = &bitbucket::Bitbucket;
                $body
            }
            Provider::Azure => {
                let $f = &azure::Azure;
                $body
            }
        }
    };
}

pub fn api_base(provider: Provider, host: &str) -> String {
    with_forge!(provider, f => f.api_base(host))
}

pub fn features(provider: Provider) -> Features {
    fn of<F: Forge>(_: &F) -> Features {
        F::FEATURES
    }
    with_forge!(provider, f => of(f))
}

/// Verifies a token and returns the user's login and display name.
pub async fn current_user(
    provider: Provider,
    host: &str,
    token: &str,
) -> Result<(String, Option<String>)> {
    with_forge!(provider, f => f.current_user(host, token).await)
}

/// Picks the account for a host: the default one if it matches, else the first match.
pub fn account_for(list: &[Account], host: &str) -> Option<Account> {
    let host = accounts::normalize_host(host);
    list.iter()
        .filter(|a| a.host == host)
        .max_by_key(|a| a.is_default)
        .cloned()
}

/// Provider by host name and URL shape, when no account says which one it is.
pub fn guess_provider(host: &str, url: &str) -> Provider {
    if url.contains("/_git/")
        || host.ends_with("dev.azure.com")
        || host.ends_with("visualstudio.com")
    {
        Provider::Azure
    } else if host == "github.com" || host.contains("github") {
        Provider::Github
    } else if host.contains("gitlab") {
        Provider::Gitlab
    } else if host.contains("bitbucket") || url.contains("/scm/") {
        Provider::Bitbucket
    } else if host.contains("gitea") || host.contains("forgejo") || host == "codeberg.org" {
        Provider::Gitea
    } else {
        Provider::Github
    }
}

fn remote_url(path: &Path) -> Result<String> {
    let remotes = repo::remotes(path)?;
    let chosen = sync::current_remote(path)?;
    remotes
        .iter()
        .find(|r| Some(&r.name) == chosen.as_ref())
        .or(remotes.first())
        .map(|r| r.url.clone())
        .ok_or_else(|| Error::Other("This repository has no remote on a hosting service.".into()))
}

pub fn target_for_url(state: &Accounts, url: &str) -> Result<Target> {
    let mut parsed = remote::parse(url)
        .ok_or_else(|| Error::Other(format!("Not a hosted repository: {url}")))?;
    // Azure DevOps Services serves SSH from its own host name.
    if parsed.host == "ssh.dev.azure.com" {
        parsed.host = "dev.azure.com".into();
    }
    let list = state.0.lock().map(|l| l.clone()).unwrap_or_default();
    let account = account_for(&list, &parsed.host);
    let provider = account
        .as_ref()
        .map(|a| a.provider)
        .unwrap_or_else(|| guess_provider(&parsed.host, url));
    let token = account.as_ref().and_then(|a| accounts::token(&a.id).ok());
    let (host, owner, web_url) = with_forge!(provider, f => {
        let host = parsed.host.clone();
        let owner = f.owner_from_remote(&parsed.owner);
        let web = f.web_url(&host, &owner, &parsed.name);
        (host, owner, web)
    });
    Ok(Target {
        provider,
        api: api_base(provider, &host),
        owner,
        name: parsed.name.clone(),
        token,
        account,
        host,
        web_url,
    })
}

fn target(state: &Accounts, path: &Path) -> Result<Target> {
    target_for_url(state, &remote_url(path)?)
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

// ---- Commands ----------------------------------------------------------------------

#[tauri::command]
pub fn hosting_repo(state: State<'_, Accounts>, path: PathBuf) -> Result<HostedRepo> {
    let t = target(&state, &path)?;
    let f = features(t.provider);
    Ok(HostedRepo {
        provider: t.provider,
        host: t.host,
        owner: t.owner,
        name: t.name,
        web_url: t.web_url,
        account: t.account.map(|a| a.login),
        features: Features {
            ci: f.ci || jenkins::config(&path).is_some(),
            ..f
        },
    })
}

#[tauri::command]
pub async fn hosting_pulls(
    state: State<'_, Accounts>,
    path: PathBuf,
    filter: String,
) -> Result<Vec<PullRequest>> {
    let t = target(&state, &path)?;
    with_forge!(t.provider, f => f.pulls(&t, &filter).await)
}

#[tauri::command]
pub async fn hosting_issues(
    state: State<'_, Accounts>,
    path: PathBuf,
    filter: String,
) -> Result<Vec<Issue>> {
    let t = target(&state, &path)?;
    with_forge!(t.provider, f => f.issues(&t, &filter).await)
}

#[tauri::command]
pub async fn hosting_runs(state: State<'_, Accounts>, path: PathBuf) -> Result<Vec<WorkflowRun>> {
    let forge = async {
        let t = target(&state, &path)?;
        with_forge!(t.provider, f => f.runs(&t).await)
    };
    let mut runs = match forge.await {
        Ok(r) => r,
        // A Jenkins-only setup still lists its builds when the host has no CI of its own.
        Err(_) if jenkins::config(&path).is_some() => Vec::new(),
        Err(e) => return Err(e),
    };
    if let Some(builds) = jenkins::builds(&path).await? {
        runs.extend(builds);
        runs.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    }
    Ok(runs)
}

#[tauri::command]
pub async fn hosting_run_jobs(
    state: State<'_, Accounts>,
    path: PathBuf,
    run: u64,
) -> Result<Vec<RunJob>> {
    if run >= jenkins::ID_BASE {
        return jenkins::jobs(&path, run).await;
    }
    let t = target(&state, &path)?;
    with_forge!(t.provider, f => f.run_jobs(&t, run).await)
}

/// Log of one CI job, at most the last 2 MB (long logs keep their end, where failures are).
#[tauri::command]
pub async fn hosting_job_log(
    state: State<'_, Accounts>,
    path: PathBuf,
    run: u64,
    job: u64,
) -> Result<String> {
    let log = if run >= jenkins::ID_BASE {
        jenkins::log(&path, run).await?
    } else {
        let t = target(&state, &path)?;
        with_forge!(t.provider, f => f.job_log(&t, run, job).await)?
    };
    Ok(tail(&log, 2 * 1024 * 1024))
}

fn tail(s: &str, max: usize) -> String {
    if s.len() <= max {
        return s.to_string();
    }
    let mut start = s.len() - max;
    while !s.is_char_boundary(start) {
        start += 1;
    }
    let cut = &s[start..];
    let cut = cut.split_once('\n').map(|(_, rest)| rest).unwrap_or(cut);
    format!("… (earlier lines omitted)\n{cut}")
}

#[tauri::command]
pub async fn hosting_releases(state: State<'_, Accounts>, path: PathBuf) -> Result<Vec<Release>> {
    let t = target(&state, &path)?;
    with_forge!(t.provider, f => f.releases(&t).await)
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
    with_forge!(t.provider, f => f.create_pull(&t, &pull).await)
}

#[tauri::command]
pub async fn hosting_user_repos(
    state: State<'_, Accounts>,
    account_id: String,
) -> Result<Vec<RemoteRepoSummary>> {
    let (a, token) = account_by_id(&state, &account_id)?;
    with_forge!(a.provider, f => f.user_repos(&a, &token).await)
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
    let repo = NewRepo {
        name,
        org: repo.org.filter(|o| !o.trim().is_empty()),
        ..repo
    };
    let (clone_url, web) = with_forge!(a.provider, f => f.create_repo(&a, &token, &repo).await)?;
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

#[tauri::command]
pub async fn hosting_pull_detail(
    state: State<'_, Accounts>,
    path: PathBuf,
    number: u64,
) -> Result<PullDetail> {
    let t = target(&state, &path)?;
    let mut detail = with_forge!(t.provider, f => f.pull_detail(&t, number).await)?;
    // Azure DevOps has no diff API: fill missing patches from the local clone when the
    // commits are there.
    if detail.files.iter().any(|f| f.patch.is_none()) {
        let p = path.clone();
        let (head, base) = (detail.head.clone(), detail.base.clone());
        let files = std::mem::take(&mut detail.files);
        detail.files =
            tauri::async_runtime::spawn_blocking(move || local_patches(&p, &base, &head, files))
                .await
                .map_err(|e| Error::Other(e.to_string()))?;
    }
    Ok(detail)
}

/// Patches for files the API returned without one, from `git diff base...head` in the
/// local clone (remote-tracking branches). Files stay without a patch when that fails.
fn local_patches(repo: &Path, base: &str, head: &str, mut files: Vec<PullFile>) -> Vec<PullFile> {
    let Ok(Some(remote)) = sync::current_remote(repo) else {
        return files;
    };
    let range = format!("{remote}/{base}...{remote}/{head}");
    for f in files.iter_mut().filter(|f| f.patch.is_none()) {
        let Ok(diff) =
            crate::git::runner::run(repo, &["diff", "--no-ext-diff", &range, "--", &f.path])
        else {
            continue;
        };
        if let Some((_, body)) = http::split_diff(&diff).into_iter().next() {
            f.additions = body.lines().filter(|l| l.starts_with('+')).count() as u64;
            f.deletions = body.lines().filter(|l| l.starts_with('-')).count() as u64;
            f.patch = Some(body);
        }
    }
    files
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
    let ev = match event.as_str() {
        "approve" => ReviewEvent::Approve,
        "request_changes" => ReviewEvent::RequestChanges,
        "comment" => ReviewEvent::Comment,
        _ => return Err(Error::Other(format!("Unknown review action: {event}"))),
    };
    if ev != ReviewEvent::Approve && body.trim().is_empty() {
        return Err(Error::Other("Write a comment first".into()));
    }
    with_forge!(t.provider, f => f.review(&t, number, ev, body.trim()).await)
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
    with_forge!(t.provider, f => f.line_comment(&t, number, &file, line, old, body.trim()).await)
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
    let m = match method.as_str() {
        "merge" => MergeMethod::Merge,
        "squash" => MergeMethod::Squash,
        "rebase" => MergeMethod::Rebase,
        _ => return Err(Error::Other(format!("Unknown merge method: {method}"))),
    };
    with_forge!(t.provider, f => f.merge(&t, number, m).await)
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
    with_forge!(a.provider, f => f.add_ssh_key(&a, &token, title.trim(), key.trim()).await)
        .map_err(|e| {
            let msg = e.to_string();
            if msg.contains("scope") || msg.contains("Access denied") {
                Error::Other(format!(
                    "{msg}\nSign in again in the browser: the sign-in asks for permission to add SSH keys."
                ))
            } else {
                Error::Other(msg)
            }
        })
}

// ---- Git credentials ---------------------------------------------------------------

/// Credentials for git network commands in `path`, from the account matching its remote host.
pub fn git_env(state: &Accounts, path: &Path) -> GitEnv {
    match remote_url(path) {
        Ok(url) => with_auth(state, &url, credentials::uses_for(path)),
        Err(_) => GitEnv::new(crate::net::git_env()),
    }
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
    let Ok(token) = accounts::token(&account.id) else {
        return env;
    };
    // Bitbucket and Azure DevOps take any user name with a personal access token over
    // HTTPS; GitLab wants "oauth2" for OAuth tokens and accepts it for personal ones.
    let login = match account.provider {
        Provider::Gitlab => "oauth2".to_string(),
        Provider::Azure => "pat".to_string(),
        _ => account.login.clone(),
    };
    env.with_credentials(&parsed.host, &login, &token, uses)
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
        assert_eq!(
            api_base(Provider::Gitlab, "gitlab.com"),
            "https://gitlab.com/api/v4"
        );
        assert_eq!(
            api_base(Provider::Bitbucket, "bb.corp"),
            "https://bb.corp/rest/api/1.0"
        );
        assert_eq!(api_base(Provider::Azure, "tfs.corp"), "https://tfs.corp");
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
    fn guesses_providers_from_urls() {
        let g = |u: &str| {
            let p = remote::parse(u).unwrap();
            guess_provider(&p.host, u)
        };
        assert_eq!(g("https://github.com/a/b.git"), Provider::Github);
        assert_eq!(g("https://gitlab.corp/g/s/app.git"), Provider::Gitlab);
        assert_eq!(g("https://codeberg.org/a/b.git"), Provider::Gitea);
        assert_eq!(g("https://git.corp/scm/SHOP/api.git"), Provider::Bitbucket);
        assert_eq!(
            g("https://tfs.corp/DefaultCollection/Shop/_git/api"),
            Provider::Azure
        );
        assert_eq!(
            g("https://dev.azure.com/acme/Shop/_git/api"),
            Provider::Azure
        );
    }

    #[test]
    fn targets_resolve_owner_and_web_url_per_provider() {
        let state = Accounts::default();
        let t = target_for_url(&state, "https://git.corp/scm/SHOP/api.git").unwrap();
        assert_eq!(
            (t.provider, t.owner.as_str()),
            (Provider::Bitbucket, "SHOP")
        );
        assert_eq!(t.web_url, "https://git.corp/projects/SHOP/repos/api");

        let t = target_for_url(&state, "https://tfs.corp/DefaultCollection/Shop/_git/api").unwrap();
        assert_eq!(
            (t.provider, t.owner.as_str()),
            (Provider::Azure, "DefaultCollection/Shop")
        );
        assert_eq!(
            t.web_url,
            "https://tfs.corp/DefaultCollection/Shop/_git/api"
        );

        let t = target_for_url(&state, "git@github.com:acme/shop.git").unwrap();
        assert_eq!(t.web_url, "https://github.com/acme/shop");
    }

    #[test]
    fn long_logs_keep_their_end() {
        let log = (0..1000).map(|i| format!("line {i}\n")).collect::<String>();
        let t = tail(&log, 100);
        assert!(t.starts_with("… (earlier lines omitted)\n"));
        assert!(t.ends_with("line 999\n"));
        assert_eq!(tail("short", 100), "short");
    }
}
