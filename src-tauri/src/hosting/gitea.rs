//! Gitea and Forgejo (API v1). The JSON follows GitHub's shape, so most parsing is shared.

use reqwest::Method;
use serde_json::{Value, json};

use super::github::{self, state_param};
use super::http::s;
use super::*;

pub struct Gitea;

impl Forge for Gitea {
    const PROVIDER: Provider = Provider::Gitea;
    const FEATURES: Features = Features {
        issues: true,
        ci: false,
        releases: true,
        ssh_keys: true,
    };

    fn api_base(&self, host: &str) -> String {
        format!("https://{host}/api/v1")
    }

    fn auth(&self, req: reqwest::RequestBuilder, token: &str) -> reqwest::RequestBuilder {
        req.header("Accept", "application/json")
            .header("Authorization", format!("token {token}"))
    }

    async fn current_user(&self, host: &str, token: &str) -> Result<(String, Option<String>)> {
        github::current_user_like_github(self, host, token).await
    }

    async fn pulls(&self, t: &Target, filter: &str) -> Result<Vec<PullRequest>> {
        let v = self
            .get(
                t,
                &format!(
                    "/repos/{}/{}/pulls?state={}&limit=50&sort=recentupdate",
                    t.owner,
                    t.name,
                    state_param(filter)
                ),
            )
            .await?;
        Ok(github::parse_pulls(&v))
    }

    async fn issues(&self, t: &Target, filter: &str) -> Result<Vec<Issue>> {
        let v = self
            .get(
                t,
                &format!(
                    "/repos/{}/{}/issues?state={}&limit=50&type=issues",
                    t.owner,
                    t.name,
                    state_param(filter)
                ),
            )
            .await?;
        Ok(github::parse_issues(&v))
    }

    async fn releases(&self, t: &Target) -> Result<Vec<Release>> {
        let v = self
            .get(
                t,
                &format!("/repos/{}/{}/releases?limit=30", t.owner, t.name),
            )
            .await?;
        Ok(github::parse_releases(&v))
    }

    async fn create_pull(&self, t: &Target, pull: &NewPull) -> Result<String> {
        // Gitea marks drafts with a title prefix ("WIP:" by default).
        let title = if pull.draft {
            format!("WIP: {}", pull.title.trim())
        } else {
            pull.title.trim().to_string()
        };
        let body = json!({
            "title": title,
            "body": pull.body.clone().unwrap_or_default(),
            "head": pull.head,
            "base": pull.base,
        });
        // Gitea marks a repository as non-empty in a background queue after the first push,
        // and refuses pull requests (404) until then; a branch published a moment ago is the
        // usual case, so wait briefly and try again.
        let path = format!("/repos/{}/{}/pulls", t.owner, t.name);
        let mut attempt = 0;
        loop {
            match self.send(t, Method::POST, &path, Some(body.clone())).await {
                Ok(v) => return Ok(s(&v["html_url"])),
                Err(e) if attempt < 5 && e.to_string().starts_with("Not found") => {
                    attempt += 1;
                    tokio::time::sleep(std::time::Duration::from_millis(400 * attempt)).await;
                }
                Err(e) => return Err(e),
            }
        }
    }

    async fn pull_detail(&self, t: &Target, number: u64) -> Result<PullDetail> {
        let base = format!("/repos/{}/{}/pulls/{number}", t.owner, t.name);
        let p = self.get(t, &base).await?;
        // Files come in pages; the server may also cap a page below the 100 asked for
        // (MAX_RESPONSE_ITEMS, 50 by default), so read until a page comes back empty.
        let mut all = Vec::new();
        for page in 1..=60 {
            let f = self
                .get(t, &format!("{base}/files?limit=100&page={page}"))
                .await?;
            match f {
                Value::Array(items) if !items.is_empty() => all.extend(items),
                _ => break,
            }
        }
        let f = Value::Array(all);
        let mut d = github::detail(number, &p, &f)?;
        // Files come without patches here; the pull request's .diff has all of them.
        if d.files.iter().all(|f| f.patch.is_none())
            && let Ok(diff) = self.get_text(t, &format!("{base}.diff")).await
        {
            let parts = http::split_diff(&diff);
            for f in &mut d.files {
                f.patch = parts
                    .iter()
                    .find(|(p, _)| *p == f.path)
                    .map(|(_, b)| b.clone());
            }
        }
        Ok(d)
    }

    async fn review(&self, t: &Target, number: u64, event: ReviewEvent, body: &str) -> Result<()> {
        let ev = match event {
            ReviewEvent::Approve => "APPROVED",
            ReviewEvent::RequestChanges => "REQUEST_CHANGES",
            ReviewEvent::Comment => "COMMENT",
        };
        self.send(
            t,
            Method::POST,
            &format!("/repos/{}/{}/pulls/{number}/reviews", t.owner, t.name),
            Some(json!({ "event": ev, "body": body })),
        )
        .await?;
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
        let key = if old { "old_position" } else { "new_position" };
        self.send(
            t,
            Method::POST,
            &format!("/repos/{}/{}/pulls/{number}/reviews", t.owner, t.name),
            Some(json!({ "event": "COMMENT", "body": "", "comments": [{ "path": file, "body": body, key: line }] })),
        )
        .await?;
        Ok(())
    }

    async fn merge(&self, t: &Target, number: u64, method: MergeMethod) -> Result<()> {
        let m = match method {
            MergeMethod::Merge => "merge",
            MergeMethod::Squash => "squash",
            MergeMethod::Rebase => "rebase",
        };
        // Gitea works out in the background whether a pull request can be merged and
        // answers 405 "Please try again later" until it has; right after opening one or
        // pushing to it, wait briefly and try again.
        let path = format!("/repos/{}/{}/pulls/{number}/merge", t.owner, t.name);
        let mut attempt = 0;
        loop {
            match self
                .send(t, Method::POST, &path, Some(json!({ "Do": m })))
                .await
            {
                Ok(_) => return Ok(()),
                Err(e) if attempt < 6 && e.to_string().contains("try again later") => {
                    attempt += 1;
                    tokio::time::sleep(std::time::Duration::from_millis(500 * attempt)).await;
                }
                Err(e) => return Err(e),
            }
        }
    }

    async fn user_repos(&self, a: &Account, token: &str) -> Result<Vec<RemoteRepoSummary>> {
        let url = format!("{}/user/repos?limit=50", self.api_base(&a.host));
        let v = self
            .account_request(a, token, Method::GET, &url, None)
            .await?;
        Ok(github::parse_repo_summaries(&v))
    }

    async fn create_repo(
        &self,
        a: &Account,
        token: &str,
        repo: &NewRepo,
    ) -> Result<(String, String)> {
        github::create_repo_like_github(self, a, token, repo).await
    }

    async fn add_ssh_key(&self, a: &Account, token: &str, title: &str, key: &str) -> Result<()> {
        let url = format!("{}/user/keys", self.api_base(&a.host));
        self.account_request(
            a,
            token,
            Method::POST,
            &url,
            Some(json!({ "title": title, "key": key })),
        )
        .await?;
        Ok(())
    }
}
