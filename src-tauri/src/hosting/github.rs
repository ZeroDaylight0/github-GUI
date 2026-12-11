//! GitHub and GitHub Enterprise Server (REST v3). Gitea reuses the parsers here, since its
//! API follows the same shape.

use reqwest::Method;
use serde_json::{Value, json};

use super::http::{arr, s};
use super::*;

pub struct GitHub;

pub fn labels(v: &Value) -> Vec<Label> {
    arr(v)
        .iter()
        .map(|l| Label {
            name: s(&l["name"]),
            color: s(&l["color"]),
        })
        .collect()
}

pub fn login(v: &Value) -> String {
    v["login"]
        .as_str()
        .or(v["username"].as_str())
        .unwrap_or("")
        .to_string()
}

pub fn parse_pulls(v: &Value) -> Vec<PullRequest> {
    arr(v)
        .iter()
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
}

pub fn parse_issues(v: &Value) -> Vec<Issue> {
    arr(v)
        .iter()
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
}

pub fn parse_releases(v: &Value) -> Vec<Release> {
    arr(v)
        .iter()
        .map(|r| {
            let assets = arr(&r["assets"]);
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
                assets: assets.len() as u64,
                downloads: assets
                    .iter()
                    .map(|x| x["download_count"].as_u64().unwrap_or(0))
                    .sum(),
            }
        })
        .collect()
}

pub fn parse_pull_files(v: &Value) -> Vec<PullFile> {
    arr(v)
        .iter()
        .map(|x| PullFile {
            path: s(&x["filename"]),
            status: s(&x["status"]),
            additions: x["additions"].as_u64().unwrap_or(0),
            deletions: x["deletions"].as_u64().unwrap_or(0),
            patch: x["patch"].as_str().map(str::to_string),
        })
        .collect()
}

pub fn parse_repo_summaries(v: &Value) -> Vec<RemoteRepoSummary> {
    arr(v)
        .iter()
        .map(|r| RemoteRepoSummary {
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
        })
        .collect()
}

pub fn state_param(state: &str) -> &'static str {
    match state {
        "closed" => "closed",
        "all" => "all",
        _ => "open",
    }
}

/// Builds the pull request detail from `/pulls/{n}` and `/pulls/{n}/files`.
pub fn detail(number: u64, p: &Value, files: &Value) -> Result<PullDetail> {
    let pr = parse_pulls(&Value::Array(vec![p.clone()]))
        .pop()
        .ok_or_else(|| Error::Other("Not found".into()))?;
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
        files: parse_pull_files(files),
    })
}

/// `POST /user/repos` or `/orgs/{org}/repos`, shared with Gitea.
pub async fn create_repo_like_github<F: Forge>(
    f: &F,
    a: &Account,
    token: &str,
    repo: &NewRepo,
) -> Result<(String, String)> {
    let api = f.api_base(&a.host);
    let url = match &repo.org {
        Some(o) => format!("{api}/orgs/{o}/repos"),
        None => format!("{api}/user/repos"),
    };
    let body = json!({
        "name": repo.name,
        "description": repo.description.clone().unwrap_or_default(),
        "private": repo.private,
    });
    let v = f
        .account_request(a, token, Method::POST, &url, Some(body))
        .await?;
    Ok((s(&v["clone_url"]), s(&v["html_url"])))
}

pub async fn current_user_like_github<F: Forge>(
    f: &F,
    host: &str,
    token: &str,
) -> Result<(String, Option<String>)> {
    let req = f.auth(
        http::client()?.get(format!("{}/user", f.api_base(host))),
        token,
    );
    let resp = req.send().await.map_err(|e| http::unreachable(host, e))?;
    if matches!(resp.status().as_u16(), 401 | 403) {
        return Err(Error::Other(
            "The token was rejected. Check that it is correct and not expired.".into(),
        ));
    }
    let v = http::check(resp, host).await?;
    let user = login(&v);
    if user.is_empty() {
        return Err(Error::Other("The server did not return a user name".into()));
    }
    let name = v["name"]
        .as_str()
        .or(v["full_name"].as_str())
        .filter(|n| !n.is_empty())
        .map(str::to_string);
    Ok((user, name))
}

impl Forge for GitHub {
    const PROVIDER: Provider = Provider::Github;
    const FEATURES: Features = Features {
        issues: true,
        ci: true,
        releases: true,
        ssh_keys: true,
    };

    fn api_base(&self, host: &str) -> String {
        if host == "github.com" {
            "https://api.github.com".into()
        } else {
            format!("https://{host}/api/v3")
        }
    }

    fn auth(&self, req: reqwest::RequestBuilder, token: &str) -> reqwest::RequestBuilder {
        req.header("Accept", "application/vnd.github+json")
            .bearer_auth(token)
            .header("X-GitHub-Api-Version", "2022-11-28")
    }

    async fn current_user(&self, host: &str, token: &str) -> Result<(String, Option<String>)> {
        current_user_like_github(self, host, token).await
    }

    async fn pulls(&self, t: &Target, filter: &str) -> Result<Vec<PullRequest>> {
        let v = self
            .get(
                t,
                &format!(
                    "/repos/{}/{}/pulls?state={}&per_page=50&sort=updated&direction=desc",
                    t.owner,
                    t.name,
                    state_param(filter)
                ),
            )
            .await?;
        Ok(parse_pulls(&v))
    }

    async fn issues(&self, t: &Target, filter: &str) -> Result<Vec<Issue>> {
        let v = self
            .get(
                t,
                &format!(
                    "/repos/{}/{}/issues?state={}&per_page=50&sort=updated",
                    t.owner,
                    t.name,
                    state_param(filter)
                ),
            )
            .await?;
        Ok(parse_issues(&v))
    }

    async fn runs(&self, t: &Target) -> Result<Vec<WorkflowRun>> {
        let v = self
            .get(
                t,
                &format!("/repos/{}/{}/actions/runs?per_page=30", t.owner, t.name),
            )
            .await?;
        Ok(arr(&v["workflow_runs"])
            .iter()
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
            .collect())
    }

    async fn run_jobs(&self, t: &Target, run: u64) -> Result<Vec<RunJob>> {
        let v = self
            .get(
                t,
                &format!(
                    "/repos/{}/{}/actions/runs/{run}/jobs?per_page=100",
                    t.owner, t.name
                ),
            )
            .await?;
        Ok(arr(&v["jobs"])
            .iter()
            .map(|j| RunJob {
                id: j["id"].as_u64().unwrap_or(0),
                name: s(&j["name"]),
                status: s(&j["status"]),
                conclusion: j["conclusion"].as_str().map(str::to_string),
            })
            .collect())
    }

    async fn job_log(&self, t: &Target, _run: u64, job: u64) -> Result<String> {
        // Answers with a redirect to a short-lived download URL; reqwest follows it.
        self.get_text(
            t,
            &format!("/repos/{}/{}/actions/jobs/{job}/logs", t.owner, t.name),
        )
        .await
    }

    async fn releases(&self, t: &Target) -> Result<Vec<Release>> {
        let v = self
            .get(
                t,
                &format!("/repos/{}/{}/releases?per_page=30", t.owner, t.name),
            )
            .await?;
        Ok(parse_releases(&v))
    }

    async fn create_pull(&self, t: &Target, pull: &NewPull) -> Result<String> {
        let body = json!({
            "title": pull.title.trim(),
            "body": pull.body.clone().unwrap_or_default(),
            "head": pull.head,
            "base": pull.base,
            "draft": pull.draft,
        });
        let v = self
            .send(
                t,
                Method::POST,
                &format!("/repos/{}/{}/pulls", t.owner, t.name),
                Some(body),
            )
            .await?;
        Ok(s(&v["html_url"]))
    }

    async fn pull_detail(&self, t: &Target, number: u64) -> Result<PullDetail> {
        let base = format!("/repos/{}/{}/pulls/{number}", t.owner, t.name);
        let p = self.get(t, &base).await?;
        // The files endpoint pages by 100; a large pull request would otherwise show only
        // its first 100 files. GitHub serves at most 3 000 (30 pages).
        let mut all = Vec::new();
        for page in 1..=30 {
            let f = self
                .get(t, &format!("{base}/files?per_page=100&page={page}"))
                .await?;
            let n = f.as_array().map_or(0, Vec::len);
            if let Value::Array(items) = f {
                all.extend(items);
            }
            if n < 100 {
                break;
            }
        }
        detail(number, &p, &Value::Array(all))
    }

    async fn review(&self, t: &Target, number: u64, event: ReviewEvent, body: &str) -> Result<()> {
        let ev = match event {
            ReviewEvent::Approve => "APPROVE",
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
        let pr = self
            .get(t, &format!("/repos/{}/{}/pulls/{number}", t.owner, t.name))
            .await?;
        self.send(
            t,
            Method::POST,
            &format!("/repos/{}/{}/pulls/{number}/comments", t.owner, t.name),
            Some(json!({
                "body": body,
                "commit_id": s(&pr["head"]["sha"]),
                "path": file,
                "line": line,
                "side": if old { "LEFT" } else { "RIGHT" },
            })),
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
        self.send(
            t,
            Method::PUT,
            &format!("/repos/{}/{}/pulls/{number}/merge", t.owner, t.name),
            Some(json!({ "merge_method": m })),
        )
        .await?;
        Ok(())
    }

    async fn user_repos(&self, a: &Account, token: &str) -> Result<Vec<RemoteRepoSummary>> {
        let url = format!(
            "{}/user/repos?per_page=100&sort=updated&affiliation=owner,collaborator,organization_member",
            self.api_base(&a.host)
        );
        let v = self
            .account_request(a, token, Method::GET, &url, None)
            .await?;
        Ok(parse_repo_summaries(&v))
    }

    async fn create_repo(
        &self,
        a: &Account,
        token: &str,
        repo: &NewRepo,
    ) -> Result<(String, String)> {
        create_repo_like_github(self, a, token, repo).await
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_api_payloads() {
        let pulls: Value = json!([{
            "number": 7, "title": "Add login", "user": {"login": "dev-a"}, "state": "closed",
            "merged_at": "2026-01-01T00:00:00Z", "draft": false, "head": {"ref": "feat"}, "base": {"ref": "main"},
            "updated_at": "2026-01-02T00:00:00Z", "html_url": "https://github.com/a/b/pull/7",
            "labels": [{"name": "ui", "color": "aa00ff"}]
        }]);
        let p = parse_pulls(&pulls);
        assert_eq!(p[0].state, "merged");
        assert_eq!(p[0].labels[0].name, "ui");

        let issues: Value = json!([
            {"number": 1, "title": "Bug", "user": {"login": "x"}, "state": "open", "comments": 3,
             "updated_at": "", "html_url": "", "labels": []},
            {"number": 2, "title": "PR", "user": {"login": "x"}, "state": "open", "comments": 0,
             "updated_at": "", "html_url": "", "labels": [], "pull_request": {"url": "u"}}
        ]);
        let i = parse_issues(&issues);
        assert_eq!(i.len(), 1);
        assert_eq!(i[0].comments, 3);
    }

    #[test]
    fn parses_releases_and_files() {
        let r = parse_releases(
            &json!([{ "tag_name": "v1", "name": "", "assets": [{"download_count": 3}, {"download_count": 4}] }]),
        );
        assert_eq!(
            (r[0].name.as_str(), r[0].assets, r[0].downloads),
            ("v1", 2, 7)
        );
        let f = parse_pull_files(
            &json!([{ "filename": "a.rs", "status": "modified", "additions": 1, "deletions": 2, "patch": "@@" }]),
        );
        assert_eq!((f[0].path.as_str(), f[0].deletions), ("a.rs", 2));
    }
}
