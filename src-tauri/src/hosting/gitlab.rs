//! GitLab, cloud and self-managed (REST v4).

use reqwest::Method;
use serde_json::{Value, json};

use super::http::{arr, s};
use super::*;

pub struct GitLab;

fn project(t: &Target) -> String {
    format!("{}%2F{}", t.owner.replace('/', "%2F"), t.name)
}

fn labels(v: &Value) -> Vec<Label> {
    arr(v)
        .iter()
        .filter_map(|l| l.as_str())
        .map(|n| Label {
            name: n.to_string(),
            color: "6e49cb".into(),
        })
        .collect()
}

fn state(filter: &str) -> &'static str {
    match filter {
        "closed" => "closed",
        "all" => "all",
        _ => "opened",
    }
}

fn open_state(v: &Value) -> String {
    match v.as_str() {
        Some("opened") => "open".into(),
        Some(other) => other.to_string(),
        None => String::new(),
    }
}

pub fn parse_mrs(v: &Value) -> Vec<PullRequest> {
    arr(v)
        .iter()
        .map(|m| PullRequest {
            number: m["iid"].as_u64().unwrap_or(0),
            title: s(&m["title"]),
            author: s(&m["author"]["username"]),
            state: open_state(&m["state"]),
            draft: m["draft"]
                .as_bool()
                .or(m["work_in_progress"].as_bool())
                .unwrap_or(false),
            head: s(&m["source_branch"]),
            base: s(&m["target_branch"]),
            updated_at: s(&m["updated_at"]),
            url: s(&m["web_url"]),
            labels: labels(&m["labels"]),
        })
        .collect()
}

fn job_status(st: &str) -> (String, Option<String>) {
    let done = matches!(st, "success" | "failed" | "canceled" | "skipped" | "manual");
    let status = if done { "completed" } else { "in_progress" };
    let conclusion = done.then(|| match st {
        "failed" => "failure".to_string(),
        "canceled" => "cancelled".to_string(),
        other => other.to_string(),
    });
    (status.into(), conclusion)
}

impl Forge for GitLab {
    const PROVIDER: Provider = Provider::Gitlab;
    const FEATURES: Features = Features {
        issues: true,
        ci: true,
        releases: true,
        ssh_keys: true,
    };

    fn api_base(&self, host: &str) -> String {
        format!("https://{host}/api/v4")
    }

    fn auth(&self, req: reqwest::RequestBuilder, token: &str) -> reqwest::RequestBuilder {
        req.header("PRIVATE-TOKEN", token)
    }

    async fn current_user(&self, host: &str, token: &str) -> Result<(String, Option<String>)> {
        let req = self.auth(
            http::client()?.get(format!("{}/user", self.api_base(host))),
            token,
        );
        let resp = req.send().await.map_err(|e| http::unreachable(host, e))?;
        if matches!(resp.status().as_u16(), 401 | 403) {
            return Err(Error::Other(
                "The token was rejected. Check that it is correct and not expired.".into(),
            ));
        }
        let v = http::check(resp, host).await?;
        let login = s(&v["username"]);
        if login.is_empty() {
            return Err(Error::Other("The server did not return a user name".into()));
        }
        Ok((
            login,
            v["name"]
                .as_str()
                .filter(|n| !n.is_empty())
                .map(str::to_string),
        ))
    }

    async fn pulls(&self, t: &Target, filter: &str) -> Result<Vec<PullRequest>> {
        // "closed" in Grafit means everything that is not open: closed and merged.
        let st = if filter == "closed" {
            "all"
        } else {
            state(filter)
        };
        let v = self
            .get(
                t,
                &format!(
                    "/projects/{}/merge_requests?state={st}&per_page=50&order_by=updated_at",
                    project(t)
                ),
            )
            .await?;
        let mut list = parse_mrs(&v);
        if filter == "closed" {
            list.retain(|p| p.state != "open");
        }
        Ok(list)
    }

    async fn issues(&self, t: &Target, filter: &str) -> Result<Vec<Issue>> {
        let v = self
            .get(
                t,
                &format!(
                    "/projects/{}/issues?state={}&per_page=50&order_by=updated_at",
                    project(t),
                    state(filter)
                ),
            )
            .await?;
        Ok(arr(&v)
            .iter()
            .map(|i| Issue {
                number: i["iid"].as_u64().unwrap_or(0),
                title: s(&i["title"]),
                author: s(&i["author"]["username"]),
                state: open_state(&i["state"]),
                comments: i["user_notes_count"].as_u64().unwrap_or(0),
                updated_at: s(&i["updated_at"]),
                url: s(&i["web_url"]),
                labels: labels(&i["labels"]),
            })
            .collect())
    }

    async fn runs(&self, t: &Target) -> Result<Vec<WorkflowRun>> {
        let v = self
            .get(
                t,
                &format!("/projects/{}/pipelines?per_page=30", project(t)),
            )
            .await?;
        Ok(arr(&v)
            .iter()
            .map(|p| {
                let (status, conclusion) = job_status(&s(&p["status"]));
                WorkflowRun {
                    id: p["id"].as_u64().unwrap_or(0),
                    name: "Pipeline".into(),
                    title: format!(
                        "Pipeline #{}",
                        p["iid"].as_u64().or(p["id"].as_u64()).unwrap_or(0)
                    ),
                    branch: s(&p["ref"]),
                    event: s(&p["source"]),
                    status,
                    conclusion,
                    sha: s(&p["sha"]).chars().take(7).collect(),
                    created_at: s(&p["created_at"]),
                    url: s(&p["web_url"]),
                }
            })
            .collect())
    }

    async fn run_jobs(&self, t: &Target, run: u64) -> Result<Vec<RunJob>> {
        let v = self
            .get(
                t,
                &format!("/projects/{}/pipelines/{run}/jobs?per_page=100", project(t)),
            )
            .await?;
        Ok(arr(&v)
            .iter()
            .map(|j| {
                let (status, conclusion) = job_status(&s(&j["status"]));
                RunJob {
                    id: j["id"].as_u64().unwrap_or(0),
                    name: format!("{} · {}", s(&j["stage"]), s(&j["name"])),
                    status,
                    conclusion,
                }
            })
            .collect())
    }

    async fn job_log(&self, t: &Target, _run: u64, job: u64) -> Result<String> {
        self.get_text(t, &format!("/projects/{}/jobs/{job}/trace", project(t)))
            .await
    }

    async fn releases(&self, t: &Target) -> Result<Vec<Release>> {
        let v = self
            .get(t, &format!("/projects/{}/releases?per_page=30", project(t)))
            .await?;
        Ok(arr(&v)
            .iter()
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
            .collect())
    }

    async fn create_pull(&self, t: &Target, pull: &NewPull) -> Result<String> {
        let title = if pull.draft {
            format!("Draft: {}", pull.title.trim())
        } else {
            pull.title.trim().to_string()
        };
        let body = json!({
            "source_branch": pull.head,
            "target_branch": pull.base,
            "title": title,
            "description": pull.body.clone().unwrap_or_default(),
        });
        let v = self
            .send(
                t,
                Method::POST,
                &format!("/projects/{}/merge_requests", project(t)),
                Some(body),
            )
            .await?;
        Ok(s(&v["web_url"]))
    }

    async fn pull_detail(&self, t: &Target, number: u64) -> Result<PullDetail> {
        let base = format!("/projects/{}/merge_requests/{number}", project(t));
        let m = self.get(t, &base).await?;
        let ch = self.get(t, &format!("{base}/changes")).await?;
        let mr = parse_mrs(&Value::Array(vec![m.clone()]))
            .pop()
            .ok_or_else(|| Error::Other("Not found".into()))?;
        let files = arr(&ch["changes"])
            .iter()
            .map(|c| {
                let diff = s(&c["diff"]);
                PullFile {
                    path: s(&c["new_path"]),
                    status: if c["new_file"].as_bool() == Some(true) {
                        "added".into()
                    } else if c["deleted_file"].as_bool() == Some(true) {
                        "removed".into()
                    } else if c["renamed_file"].as_bool() == Some(true) {
                        "renamed".into()
                    } else {
                        "modified".into()
                    },
                    additions: diff.lines().filter(|l| l.starts_with('+')).count() as u64,
                    deletions: diff.lines().filter(|l| l.starts_with('-')).count() as u64,
                    patch: Some(diff),
                }
            })
            .collect();
        Ok(PullDetail {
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
        })
    }

    async fn review(&self, t: &Target, number: u64, event: ReviewEvent, body: &str) -> Result<()> {
        let base = format!("/projects/{}/merge_requests/{number}", project(t));
        match event {
            ReviewEvent::Approve => {
                self.send(t, Method::POST, &format!("{base}/approve"), None)
                    .await?;
            }
            // GitLab has no "request changes" state before 17.x; revoke an approval if any.
            ReviewEvent::RequestChanges => {
                let _ = self
                    .send(t, Method::POST, &format!("{base}/unapprove"), None)
                    .await;
            }
            ReviewEvent::Comment => {}
        }
        if !body.is_empty() {
            self.send(
                t,
                Method::POST,
                &format!("{base}/notes"),
                Some(json!({ "body": body })),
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
        let base = format!("/projects/{}/merge_requests/{number}", project(t));
        let mr = self.get(t, &base).await?;
        let refs = &mr["diff_refs"];
        let mut position = json!({
            "position_type": "text",
            "base_sha": refs["base_sha"],
            "start_sha": refs["start_sha"],
            "head_sha": refs["head_sha"],
            "new_path": file,
            "old_path": file,
        });
        position[if old { "old_line" } else { "new_line" }] = json!(line);
        self.send(
            t,
            Method::POST,
            &format!("{base}/discussions"),
            Some(json!({ "body": body, "position": position })),
        )
        .await?;
        Ok(())
    }

    async fn merge(&self, t: &Target, number: u64, method: MergeMethod) -> Result<()> {
        let base = format!("/projects/{}/merge_requests/{number}", project(t));
        if method == MergeMethod::Rebase {
            // GitLab rebases the source branch first, then merges fast-forward.
            self.send(t, Method::PUT, &format!("{base}/rebase"), None)
                .await?;
        }
        self.send(
            t,
            Method::PUT,
            &format!("{base}/merge"),
            Some(json!({ "squash": method == MergeMethod::Squash })),
        )
        .await?;
        Ok(())
    }

    async fn user_repos(&self, a: &Account, token: &str) -> Result<Vec<RemoteRepoSummary>> {
        let url = format!(
            "{}/projects?membership=true&per_page=100&order_by=last_activity_at",
            self.api_base(&a.host)
        );
        let v = self
            .account_request(a, token, Method::GET, &url, None)
            .await?;
        Ok(arr(&v)
            .iter()
            .map(|r| RemoteRepoSummary {
                full_name: s(&r["path_with_namespace"]),
                description: r["description"]
                    .as_str()
                    .filter(|d| !d.is_empty())
                    .map(str::to_string),
                private: r["visibility"].as_str() != Some("public"),
                clone_url: s(&r["http_url_to_repo"]),
                updated_at: s(&r["last_activity_at"]),
                stars: r["star_count"].as_u64().unwrap_or(0),
            })
            .collect())
    }

    async fn create_repo(
        &self,
        a: &Account,
        token: &str,
        repo: &NewRepo,
    ) -> Result<(String, String)> {
        let api = self.api_base(&a.host);
        let mut body = json!({
            "name": repo.name,
            "description": repo.description.clone().unwrap_or_default(),
            "visibility": if repo.private { "private" } else { "public" },
        });
        if let Some(group) = &repo.org {
            let g = self
                .account_request(
                    a,
                    token,
                    Method::GET,
                    &format!("{api}/groups/{}", group.replace('/', "%2F")),
                    None,
                )
                .await?;
            body["namespace_id"] = g["id"].clone();
        }
        let v = self
            .account_request(
                a,
                token,
                Method::POST,
                &format!("{api}/projects"),
                Some(body),
            )
            .await?;
        Ok((s(&v["http_url_to_repo"]), s(&v["web_url"])))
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
    fn parses_merge_requests() {
        let v: Value = json!([{
            "iid": 12, "title": "Fix login", "author": {"username": "dev-b"}, "state": "opened", "draft": true,
            "source_branch": "fix/login", "target_branch": "main", "updated_at": "2026-01-01T00:00:00Z",
            "web_url": "https://gitlab.com/a/b/-/merge_requests/12", "labels": ["bug"]
        }]);
        let m = parse_mrs(&v);
        assert_eq!(
            (m[0].number, m[0].state.as_str(), m[0].draft),
            (12, "open", true)
        );
        assert_eq!(m[0].labels[0].name, "bug");
    }

    #[test]
    fn maps_job_states() {
        assert_eq!(
            job_status("failed"),
            ("completed".into(), Some("failure".into()))
        );
        assert_eq!(job_status("running"), ("in_progress".into(), None));
    }
}
