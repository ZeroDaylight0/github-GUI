//! Bitbucket Data Center and Server (REST 1.0), signed in with an HTTP access token.
//!
//! Remotes look like `https://host/scm/PROJ/repo.git` or `ssh://git@host:7999/proj/repo.git`;
//! the owner is the project key (`~user` for personal repositories).

use reqwest::Method;
use serde_json::{Value, json};

use super::http::{arr, millis_to_rfc3339, s};
use super::*;

pub struct Bitbucket;

fn repo_path(t: &Target) -> String {
    format!("/projects/{}/repos/{}", t.owner, t.name)
}

fn pr_state(v: &Value) -> String {
    match v.as_str() {
        Some("OPEN") => "open".into(),
        Some("MERGED") => "merged".into(),
        Some("DECLINED") => "closed".into(),
        Some(other) => other.to_ascii_lowercase(),
        None => String::new(),
    }
}

fn self_link(v: &Value) -> String {
    s(&v["links"]["self"][0]["href"])
}

pub fn parse_pulls(v: &Value) -> Vec<PullRequest> {
    arr(&v["values"])
        .iter()
        .map(|p| PullRequest {
            number: p["id"].as_u64().unwrap_or(0),
            title: s(&p["title"]),
            author: s(&p["author"]["user"]["name"]),
            state: pr_state(&p["state"]),
            draft: p["draft"].as_bool().unwrap_or(false),
            head: s(&p["fromRef"]["displayId"]),
            base: s(&p["toRef"]["displayId"]),
            updated_at: millis_to_rfc3339(p["updatedDate"].as_i64().unwrap_or(0)),
            url: self_link(p),
            labels: Vec::new(),
        })
        .collect()
}

fn change_status(t: &str) -> &'static str {
    match t {
        "ADD" | "COPY" => "added",
        "DELETE" => "removed",
        "MOVE" => "renamed",
        _ => "modified",
    }
}

pub fn parse_repos(v: &Value) -> Vec<RemoteRepoSummary> {
    arr(&v["values"])
        .iter()
        .map(|r| RemoteRepoSummary {
            full_name: format!("{}/{}", s(&r["project"]["key"]), s(&r["slug"])),
            description: r["description"].as_str().map(str::to_string),
            private: !r["public"].as_bool().unwrap_or(false),
            clone_url: arr(&r["links"]["clone"])
                .iter()
                .find(|c| c["name"].as_str() == Some("http"))
                .map(|c| s(&c["href"]))
                .unwrap_or_default(),
            updated_at: String::new(),
            stars: 0,
        })
        .collect()
}

impl Bitbucket {
    async fn version(&self, t: &Target, number: u64) -> Result<i64> {
        let p = self
            .get(t, &format!("{}/pull-requests/{number}", repo_path(t)))
            .await?;
        Ok(p["version"].as_i64().unwrap_or(0))
    }
}

impl Forge for Bitbucket {
    const PROVIDER: Provider = Provider::Bitbucket;
    const FEATURES: Features = Features {
        issues: false,
        ci: false,
        releases: false,
        ssh_keys: true,
    };

    fn api_base(&self, host: &str) -> String {
        format!("https://{host}/rest/api/1.0")
    }

    fn auth(&self, req: reqwest::RequestBuilder, token: &str) -> reqwest::RequestBuilder {
        req.header("Accept", "application/json").bearer_auth(token)
    }

    fn owner_from_remote(&self, owner: &str) -> String {
        owner.trim_start_matches("scm/").to_ascii_uppercase()
    }

    fn web_url(&self, host: &str, owner: &str, name: &str) -> String {
        if let Some(user) = owner.strip_prefix('~') {
            format!(
                "https://{host}/users/{}/repos/{name}",
                user.to_ascii_lowercase()
            )
        } else {
            format!("https://{host}/projects/{owner}/repos/{name}")
        }
    }

    async fn current_user(&self, host: &str, token: &str) -> Result<(String, Option<String>)> {
        // Every answer names the signed-in user in X-AUSERNAME.
        let url = format!("{}/application-properties", self.api_base(host));
        let resp = self
            .auth(http::client()?.get(url), token)
            .send()
            .await
            .map_err(|e| http::unreachable(host, e))?;
        if matches!(resp.status().as_u16(), 401 | 403) {
            return Err(Error::Other(
                "The token was rejected. Check that it is correct and not expired.".into(),
            ));
        }
        let login = resp
            .headers()
            .get("X-AUSERNAME")
            .and_then(|v| v.to_str().ok())
            .map(str::to_string)
            .ok_or_else(|| {
                Error::Other(format!(
                    "{host} did not say who the token belongs to. Is it Bitbucket Data Center?"
                ))
            })?;
        http::check(resp, host).await?;
        let user = self
            .auth(
                http::client()?.get(format!("{}/users/{login}", self.api_base(host))),
                token,
            )
            .send()
            .await
            .map_err(|e| http::unreachable(host, e))?;
        let name = http::check(user, host)
            .await
            .ok()
            .and_then(|u| u["displayName"].as_str().map(str::to_string));
        Ok((login, name))
    }

    async fn pulls(&self, t: &Target, filter: &str) -> Result<Vec<PullRequest>> {
        let st = match filter {
            "closed" => "ALL",
            "all" => "ALL",
            _ => "OPEN",
        };
        let v = self
            .get(
                t,
                &format!(
                    "{}/pull-requests?state={st}&order=NEWEST&limit=50",
                    repo_path(t)
                ),
            )
            .await?;
        let mut list = parse_pulls(&v);
        if filter == "closed" {
            list.retain(|p| p.state != "open");
        }
        Ok(list)
    }

    async fn create_pull(&self, t: &Target, pull: &NewPull) -> Result<String> {
        let body = json!({
            "title": pull.title.trim(),
            "description": pull.body.clone().unwrap_or_default(),
            "draft": pull.draft,
            "fromRef": { "id": format!("refs/heads/{}", pull.head) },
            "toRef": { "id": format!("refs/heads/{}", pull.base) },
        });
        let v = self
            .send(
                t,
                Method::POST,
                &format!("{}/pull-requests", repo_path(t)),
                Some(body),
            )
            .await?;
        Ok(self_link(&v))
    }

    async fn pull_detail(&self, t: &Target, number: u64) -> Result<PullDetail> {
        let base = format!("{}/pull-requests/{number}", repo_path(t));
        let p = self.get(t, &base).await?;
        let changes = self.get(t, &format!("{base}/changes?limit=1000")).await?;
        let diff = self
            .get_text(t, &format!("{base}.diff"))
            .await
            .unwrap_or_default();
        let parts = http::split_diff(&diff);
        let files = arr(&changes["values"])
            .iter()
            .map(|c| {
                let path = s(&c["path"]["toString"]);
                let patch = parts
                    .iter()
                    .find(|(p, _)| *p == path)
                    .map(|(_, b)| b.clone());
                let count = |ch: char| {
                    patch
                        .as_deref()
                        .map(|b| b.lines().filter(|l| l.starts_with(ch)).count() as u64)
                        .unwrap_or(0)
                };
                PullFile {
                    status: change_status(c["type"].as_str().unwrap_or("")).into(),
                    additions: count('+'),
                    deletions: count('-'),
                    path,
                    patch,
                }
            })
            .collect();
        let pr = parse_pulls(&json!({ "values": [p.clone()] }))
            .pop()
            .ok_or_else(|| Error::Other("Not found".into()))?;
        let mergeable = self
            .get(t, &format!("{base}/merge"))
            .await
            .ok()
            .and_then(|m| m["canMerge"].as_bool());
        Ok(PullDetail {
            number,
            title: pr.title,
            body: s(&p["description"]),
            author: pr.author,
            state: pr.state,
            draft: pr.draft,
            head: pr.head,
            base: pr.base,
            url: pr.url,
            mergeable,
            files,
        })
    }

    async fn review(&self, t: &Target, number: u64, event: ReviewEvent, body: &str) -> Result<()> {
        let base = format!("{}/pull-requests/{number}", repo_path(t));
        let me = t
            .account
            .as_ref()
            .map(|a| a.login.clone())
            .unwrap_or_default();
        let status = match event {
            ReviewEvent::Approve => Some("APPROVED"),
            ReviewEvent::RequestChanges => Some("NEEDS_WORK"),
            ReviewEvent::Comment => None,
        };
        if let Some(st) = status {
            self.send(
                t,
                Method::PUT,
                &format!("{base}/participants/{me}"),
                Some(json!({ "user": { "name": me }, "approved": st == "APPROVED", "status": st })),
            )
            .await?;
        }
        if !body.is_empty() {
            self.send(
                t,
                Method::POST,
                &format!("{base}/comments"),
                Some(json!({ "text": body })),
            )
            .await?;
        }
        Ok(())
    }

    async fn line_comment(
        &self,
        t: &Target,
        number: u64,
        file: &str,
        line: u64,
        old: bool,
        body: &str,
    ) -> Result<()> {
        self.send(
            t,
            Method::POST,
            &format!("{}/pull-requests/{number}/comments", repo_path(t)),
            Some(json!({
                "text": body,
                "anchor": {
                    "path": file,
                    "line": line,
                    "lineType": if old { "REMOVED" } else { "ADDED" },
                    "fileType": if old { "FROM" } else { "TO" },
                    "diffType": "EFFECTIVE",
                }
            })),
        )
        .await?;
        Ok(())
    }

    async fn merge(&self, t: &Target, number: u64, method: MergeMethod) -> Result<()> {
        let version = self.version(t, number).await?;
        let strategy = match method {
            MergeMethod::Merge => "no-ff",
            MergeMethod::Squash => "squash",
            MergeMethod::Rebase => "rebase-no-ff",
        };
        self.send(
            t,
            Method::POST,
            &format!(
                "{}/pull-requests/{number}/merge?version={version}",
                repo_path(t)
            ),
            Some(json!({ "strategyId": strategy })),
        )
        .await?;
        Ok(())
    }

    async fn user_repos(&self, a: &Account, token: &str) -> Result<Vec<RemoteRepoSummary>> {
        let url = format!(
            "{}/repos?limit=100&permission=REPO_READ",
            self.api_base(&a.host)
        );
        let v = self
            .account_request(a, token, Method::GET, &url, None)
            .await?;
        Ok(parse_repos(&v))
    }

    async fn create_repo(
        &self,
        a: &Account,
        token: &str,
        repo: &NewRepo,
    ) -> Result<(String, String)> {
        let project = repo.org.clone().unwrap_or_else(|| format!("~{}", a.login));
        let url = format!("{}/projects/{project}/repos", self.api_base(&a.host));
        let v = self
            .account_request(
                a,
                token,
                Method::POST,
                &url,
                Some(json!({ "name": repo.name, "description": repo.description.clone().unwrap_or_default(), "public": !repo.private })),
            )
            .await?;
        let clone = parse_repos(&json!({ "values": [v.clone()] }))
            .pop()
            .map(|r| r.clone_url)
            .unwrap_or_default();
        Ok((clone, self_link(&v)))
    }

    async fn add_ssh_key(&self, a: &Account, token: &str, title: &str, key: &str) -> Result<()> {
        let url = format!("https://{}/rest/ssh/1.0/keys", a.host);
        self.account_request(
            a,
            token,
            Method::POST,
            &url,
            Some(json!({ "text": key, "label": title })),
        )
        .await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_pull_requests() {
        let v = json!({ "values": [{
            "id": 5, "title": "Payments", "state": "OPEN", "draft": false, "updatedDate": 1_764_288_000_000_i64,
            "author": { "user": { "name": "dev" } },
            "fromRef": { "displayId": "feature/pay" }, "toRef": { "displayId": "main" },
            "links": { "self": [{ "href": "https://bb.corp/projects/SHOP/repos/api/pull-requests/5" }] }
        }, { "id": 4, "title": "Old", "state": "DECLINED", "updatedDate": 0, "author": {"user": {"name": "x"}},
             "fromRef": {}, "toRef": {}, "links": {} }]});
        let p = parse_pulls(&v);
        assert_eq!(
            (p[0].number, p[0].state.as_str(), p[0].head.as_str()),
            (5, "open", "feature/pay")
        );
        assert_eq!(p[0].updated_at, "2025-11-28T00:00:00Z");
        assert_eq!(p[1].state, "closed");
    }

    #[test]
    fn owners_and_web_urls() {
        let b = Bitbucket;
        assert_eq!(b.owner_from_remote("scm/shop"), "SHOP");
        assert_eq!(b.owner_from_remote("~dev"), "~DEV");
        assert_eq!(
            b.web_url("bb.corp", "SHOP", "api"),
            "https://bb.corp/projects/SHOP/repos/api"
        );
        assert_eq!(
            b.web_url("bb.corp", "~DEV", "x"),
            "https://bb.corp/users/dev/repos/x"
        );
    }

    #[test]
    fn parses_repositories() {
        let v = json!({ "values": [{ "slug": "api", "project": { "key": "SHOP" }, "public": false,
            "links": { "clone": [{ "name": "ssh", "href": "ssh://git@bb.corp:7999/shop/api.git" }, { "name": "http", "href": "https://bb.corp/scm/shop/api.git" }] } }]});
        let r = parse_repos(&v);
        assert_eq!(
            (
                r[0].full_name.as_str(),
                r[0].clone_url.as_str(),
                r[0].private
            ),
            ("SHOP/api", "https://bb.corp/scm/shop/api.git", true)
        );
    }
}
