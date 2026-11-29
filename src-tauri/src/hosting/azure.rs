//! Azure DevOps Server (on-premises, 2019 and later) and Azure DevOps Services, signed in
//! with a personal access token.
//!
//! Remotes look like `https://host/Collection/Project/_git/repo`,
//! `https://dev.azure.com/org/Project/_git/repo` or `git@ssh.dev.azure.com:v3/org/Project/repo`;
//! the owner is `Collection/Project` (or `org/Project`). Work items stand in for issues and
//! Azure Pipelines builds for CI runs.

use base64::Engine;
use reqwest::Method;
use serde_json::{Value, json};

use super::http::{arr, s};
use super::*;

pub struct Azure;

const V: &str = "api-version=5.0";

fn repo_api(t: &Target) -> String {
    format!("/{}/_apis/git/repositories/{}", t.owner, t.name)
}

/// The collection (or organization) part of `Collection/Project`.
fn collection(owner: &str) -> &str {
    owner.rsplit_once('/').map(|(c, _)| c).unwrap_or(owner)
}

fn branch(r: &Value) -> String {
    s(r).trim_start_matches("refs/heads/").to_string()
}

fn pr_state(v: &Value) -> String {
    match v.as_str() {
        Some("active") => "open".into(),
        Some("completed") => "merged".into(),
        Some("abandoned") => "closed".into(),
        Some(other) => other.into(),
        None => String::new(),
    }
}

fn pr_web(t: &Target, id: u64) -> String {
    format!("{}/pullrequest/{id}", t.web_url)
}

pub fn parse_pulls(t: &Target, v: &Value) -> Vec<PullRequest> {
    arr(&v["value"])
        .iter()
        .map(|p| {
            let id = p["pullRequestId"].as_u64().unwrap_or(0);
            PullRequest {
                number: id,
                title: s(&p["title"]),
                author: p["createdBy"]["uniqueName"]
                    .as_str()
                    .or(p["createdBy"]["displayName"].as_str())
                    .unwrap_or("")
                    .to_string(),
                state: pr_state(&p["status"]),
                draft: p["isDraft"].as_bool().unwrap_or(false),
                head: branch(&p["sourceRefName"]),
                base: branch(&p["targetRefName"]),
                updated_at: p["closedDate"]
                    .as_str()
                    .or(p["creationDate"].as_str())
                    .unwrap_or("")
                    .to_string(),
                url: pr_web(t, id),
                labels: arr(&p["labels"])
                    .iter()
                    .map(|l| Label {
                        name: s(&l["name"]),
                        color: "0078d4".into(),
                    })
                    .collect(),
            }
        })
        .collect()
}

fn build_state(status: &str, result: Option<&str>) -> (String, Option<String>) {
    if status != "completed" {
        return ("in_progress".into(), None);
    }
    let c = match result {
        Some("succeeded") => "success",
        Some("partiallySucceeded") => "neutral",
        Some("failed") => "failure",
        Some("canceled") => "cancelled",
        Some(other) => other,
        None => "neutral",
    };
    ("completed".into(), Some(c.to_string()))
}

impl Azure {
    /// The signed-in user's id, needed to vote on a pull request.
    async fn my_id(&self, t: &Target) -> Result<String> {
        let v = self
            .get(
                t,
                &format!("/{}/_apis/connectionData", collection(&t.owner)),
            )
            .await?;
        Ok(s(&v["authenticatedUser"]["id"]))
    }

    async fn last_iteration(&self, t: &Target, number: u64) -> Result<u64> {
        let v = self
            .get(
                t,
                &format!("{}/pullRequests/{number}/iterations?{V}", repo_api(t)),
            )
            .await?;
        Ok(arr(&v["value"])
            .iter()
            .filter_map(|i| i["id"].as_u64())
            .max()
            .unwrap_or(1))
    }
}

impl Forge for Azure {
    const PROVIDER: Provider = Provider::Azure;
    const FEATURES: Features = Features {
        issues: true,
        ci: true,
        releases: false,
        ssh_keys: false,
    };

    fn api_base(&self, host: &str) -> String {
        format!("https://{host}")
    }

    fn auth(&self, req: reqwest::RequestBuilder, token: &str) -> reqwest::RequestBuilder {
        let basic = base64::engine::general_purpose::STANDARD.encode(format!(":{token}"));
        req.header("Accept", "application/json")
            .header("Authorization", format!("Basic {basic}"))
    }

    fn owner_from_remote(&self, owner: &str) -> String {
        owner
            .trim_start_matches("v3/")
            .trim_end_matches("/_git")
            .to_string()
    }

    fn web_url(&self, host: &str, owner: &str, name: &str) -> String {
        format!("https://{host}/{owner}/_git/{name}")
    }

    async fn current_user(&self, host: &str, token: &str) -> Result<(String, Option<String>)> {
        let mut urls = vec![
            format!("https://{host}/_apis/connectionData"),
            format!("https://{host}/tfs/_apis/connectionData"),
        ];
        if host == "dev.azure.com" {
            urls.insert(
                0,
                format!("https://app.vssps.visualstudio.com/_apis/profile/profiles/me?{V}"),
            );
        }
        let mut last = Error::Other(format!("{host} is not an Azure DevOps server."));
        for url in urls {
            let resp = match self.auth(http::client()?.get(&url), token).send().await {
                Ok(r) => r,
                Err(e) => {
                    last = http::unreachable(host, e);
                    continue;
                }
            };
            if matches!(resp.status().as_u16(), 401 | 403) {
                return Err(Error::Other(
                    "The token was rejected. Check that it is correct and not expired.".into(),
                ));
            }
            match http::check(resp, host).await {
                Ok(v) => {
                    let u = if v["authenticatedUser"].is_object() {
                        &v["authenticatedUser"]
                    } else {
                        &v
                    };
                    let login = u["properties"]["Account"]["$value"]
                        .as_str()
                        .or(u["emailAddress"].as_str())
                        .or(u["providerDisplayName"].as_str())
                        .unwrap_or("")
                        .to_string();
                    if login.is_empty() {
                        continue;
                    }
                    let name = u["providerDisplayName"]
                        .as_str()
                        .or(u["displayName"].as_str())
                        .map(str::to_string);
                    return Ok((login, name));
                }
                Err(e) => last = e,
            }
        }
        Err(last)
    }

    async fn pulls(&self, t: &Target, filter: &str) -> Result<Vec<PullRequest>> {
        let st = match filter {
            "closed" | "all" => "all",
            _ => "active",
        };
        let v = self
            .get(
                t,
                &format!(
                    "{}/pullrequests?searchCriteria.status={st}&$top=50&{V}",
                    repo_api(t)
                ),
            )
            .await?;
        let mut list = parse_pulls(t, &v);
        if filter == "closed" {
            list.retain(|p| p.state != "open");
        }
        Ok(list)
    }

    async fn issues(&self, t: &Target, filter: &str) -> Result<Vec<Issue>> {
        let cond = match filter {
            "closed" => "AND [System.State] IN ('Closed', 'Done', 'Removed', 'Resolved')",
            "all" => "",
            _ => "AND [System.State] NOT IN ('Closed', 'Done', 'Removed', 'Resolved')",
        };
        let query = format!(
            "SELECT [System.Id] FROM WorkItems WHERE [System.TeamProject] = @project {cond} ORDER BY [System.ChangedDate] DESC"
        );
        let found = self
            .send(
                t,
                Method::POST,
                &format!("/{}/_apis/wit/wiql?$top=50&{V}", t.owner),
                Some(json!({ "query": query })),
            )
            .await?;
        let ids: Vec<String> = arr(&found["workItems"])
            .iter()
            .filter_map(|w| w["id"].as_u64())
            .take(50)
            .map(|i| i.to_string())
            .collect();
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let v = self
            .get(
                t,
                &format!(
                    "/{}/_apis/wit/workitems?ids={}&fields=System.Title,System.State,System.CreatedBy,System.ChangedDate,System.CommentCount,System.Tags&{V}",
                    collection(&t.owner),
                    ids.join(",")
                ),
            )
            .await?;
        Ok(arr(&v["value"])
            .iter()
            .map(|w| {
                let f = &w["fields"];
                let id = w["id"].as_u64().unwrap_or(0);
                let state = s(&f["System.State"]);
                let closed = matches!(state.as_str(), "Closed" | "Done" | "Removed" | "Resolved");
                Issue {
                    number: id,
                    title: s(&f["System.Title"]),
                    author: f["System.CreatedBy"]["uniqueName"]
                        .as_str()
                        .or(f["System.CreatedBy"].as_str())
                        .unwrap_or("")
                        .to_string(),
                    state: if closed {
                        "closed".into()
                    } else {
                        "open".into()
                    },
                    comments: f["System.CommentCount"].as_u64().unwrap_or(0),
                    updated_at: s(&f["System.ChangedDate"]),
                    url: format!("https://{}/{}/_workitems/edit/{id}", t.host, t.owner),
                    labels: s(&f["System.Tags"])
                        .split(';')
                        .map(str::trim)
                        .filter(|x| !x.is_empty())
                        .map(|x| Label {
                            name: x.to_string(),
                            color: "0078d4".into(),
                        })
                        .collect(),
                }
            })
            .collect())
    }

    async fn runs(&self, t: &Target) -> Result<Vec<WorkflowRun>> {
        let repo = self.get(t, &format!("{}?{V}", repo_api(t))).await?;
        let id = s(&repo["id"]);
        let v = self
            .get(
                t,
                &format!(
                    "/{}/_apis/build/builds?repositoryId={id}&repositoryType=TfsGit&$top=30&{V}",
                    t.owner
                ),
            )
            .await?;
        Ok(arr(&v["value"])
            .iter()
            .map(|b| {
                let (status, conclusion) =
                    build_state(b["status"].as_str().unwrap_or(""), b["result"].as_str());
                WorkflowRun {
                    id: b["id"].as_u64().unwrap_or(0),
                    name: s(&b["definition"]["name"]),
                    title: format!("{} {}", s(&b["definition"]["name"]), s(&b["buildNumber"])),
                    branch: branch(&b["sourceBranch"]),
                    event: s(&b["reason"]),
                    status,
                    conclusion,
                    sha: s(&b["sourceVersion"]).chars().take(7).collect(),
                    created_at: s(&b["queueTime"]),
                    url: s(&b["_links"]["web"]["href"]),
                }
            })
            .collect())
    }

    async fn run_jobs(&self, t: &Target, run: u64) -> Result<Vec<RunJob>> {
        let v = self
            .get(
                t,
                &format!("/{}/_apis/build/builds/{run}/timeline?{V}", t.owner),
            )
            .await?;
        Ok(arr(&v["records"])
            .iter()
            .filter(|r| r["type"].as_str() == Some("Job") || r["type"].as_str() == Some("Task"))
            .filter_map(|r| {
                let log = r["log"]["id"].as_u64()?;
                let (status, conclusion) = build_state(
                    if r["state"].as_str() == Some("completed") {
                        "completed"
                    } else {
                        ""
                    },
                    r["result"].as_str(),
                );
                Some(RunJob {
                    id: log,
                    name: s(&r["name"]),
                    status,
                    conclusion,
                })
            })
            .collect())
    }

    async fn job_log(&self, t: &Target, run: u64, job: u64) -> Result<String> {
        let v = self
            .get(
                t,
                &format!("/{}/_apis/build/builds/{run}/logs/{job}?{V}", t.owner),
            )
            .await?;
        Ok(arr(&v["value"])
            .iter()
            .filter_map(Value::as_str)
            .collect::<Vec<_>>()
            .join("\n"))
    }

    async fn create_pull(&self, t: &Target, pull: &NewPull) -> Result<String> {
        let v = self
            .send(
                t,
                Method::POST,
                &format!("{}/pullrequests?{V}", repo_api(t)),
                Some(json!({
                    "sourceRefName": format!("refs/heads/{}", pull.head),
                    "targetRefName": format!("refs/heads/{}", pull.base),
                    "title": pull.title.trim(),
                    "description": pull.body.clone().unwrap_or_default(),
                    "isDraft": pull.draft,
                })),
            )
            .await?;
        Ok(pr_web(t, v["pullRequestId"].as_u64().unwrap_or(0)))
    }

    async fn pull_detail(&self, t: &Target, number: u64) -> Result<PullDetail> {
        let p = self
            .get(t, &format!("{}/pullRequests/{number}?{V}", repo_api(t)))
            .await?;
        let it = self.last_iteration(t, number).await?;
        let ch = self
            .get(
                t,
                &format!(
                    "{}/pullRequests/{number}/iterations/{it}/changes?$top=1000&{V}",
                    repo_api(t)
                ),
            )
            .await?;
        let files = arr(&ch["changeEntries"])
            .iter()
            .filter(|c| c["item"]["gitObjectType"].as_str() != Some("tree"))
            .map(|c| {
                let kind = s(&c["changeType"]);
                PullFile {
                    path: s(&c["item"]["path"]).trim_start_matches('/').to_string(),
                    status: if kind.contains("add") {
                        "added"
                    } else if kind.contains("delete") {
                        "removed"
                    } else if kind.contains("rename") {
                        "renamed"
                    } else {
                        "modified"
                    }
                    .into(),
                    additions: 0,
                    deletions: 0,
                    // No diff API: patches come from the local clone (see hosting_pull_detail).
                    patch: None,
                }
            })
            .collect();
        let pr = parse_pulls(t, &json!({ "value": [p.clone()] }))
            .pop()
            .ok_or_else(|| Error::Other("Not found".into()))?;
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
            mergeable: p["mergeStatus"].as_str().map(|m| m == "succeeded"),
            files,
        })
    }

    async fn review(&self, t: &Target, number: u64, event: ReviewEvent, body: &str) -> Result<()> {
        let vote = match event {
            ReviewEvent::Approve => Some(10),
            ReviewEvent::RequestChanges => Some(-5),
            ReviewEvent::Comment => None,
        };
        if let Some(vote) = vote {
            let me = self.my_id(t).await?;
            self.send(
                t,
                Method::PUT,
                &format!("{}/pullRequests/{number}/reviewers/{me}?{V}", repo_api(t)),
                Some(json!({ "vote": vote })),
            )
            .await?;
        }
        if !body.is_empty() {
            self.send(
                t,
                Method::POST,
                &format!("{}/pullRequests/{number}/threads?{V}", repo_api(t)),
                Some(json!({ "comments": [{ "parentCommentId": 0, "content": body, "commentType": 1 }], "status": 1 })),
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
        let pos = json!({ "line": line, "offset": 1 });
        let ctx = if old {
            json!({ "filePath": format!("/{file}"), "leftFileStart": pos, "leftFileEnd": pos })
        } else {
            json!({ "filePath": format!("/{file}"), "rightFileStart": pos, "rightFileEnd": pos })
        };
        self.send(
            t,
            Method::POST,
            &format!("{}/pullRequests/{number}/threads?{V}", repo_api(t)),
            Some(json!({
                "comments": [{ "parentCommentId": 0, "content": body, "commentType": 1 }],
                "status": 1,
                "threadContext": ctx,
            })),
        )
        .await?;
        Ok(())
    }

    async fn merge(&self, t: &Target, number: u64, method: MergeMethod) -> Result<()> {
        let p = self
            .get(t, &format!("{}/pullRequests/{number}?{V}", repo_api(t)))
            .await?;
        let strategy = match method {
            MergeMethod::Merge => "noFastForward",
            MergeMethod::Squash => "squash",
            MergeMethod::Rebase => "rebase",
        };
        self.send(
            t,
            Method::PATCH,
            &format!("{}/pullRequests/{number}?{V}", repo_api(t)),
            Some(json!({
                "status": "completed",
                "lastMergeSourceCommit": p["lastMergeSourceCommit"],
                "completionOptions": { "mergeStrategy": strategy, "squashMerge": method == MergeMethod::Squash },
            })),
        )
        .await?;
        Ok(())
    }

    async fn user_repos(&self, a: &Account, token: &str) -> Result<Vec<RemoteRepoSummary>> {
        // On-premises: every collection on the server. Services: every organization the
        // user belongs to.
        let mut roots: Vec<String> = Vec::new();
        if a.host == "dev.azure.com" {
            let me = self
                .account_request(
                    a,
                    token,
                    Method::GET,
                    &format!("https://app.vssps.visualstudio.com/_apis/profile/profiles/me?{V}"),
                    None,
                )
                .await?;
            let orgs = self
                .account_request(
                    a,
                    token,
                    Method::GET,
                    &format!(
                        "https://app.vssps.visualstudio.com/_apis/accounts?memberId={}&{V}",
                        s(&me["id"])
                    ),
                    None,
                )
                .await?;
            roots.extend(
                arr(&orgs["value"])
                    .iter()
                    .map(|o| format!("https://dev.azure.com/{}", s(&o["accountName"]))),
            );
        } else {
            let cols = self
                .account_request(
                    a,
                    token,
                    Method::GET,
                    &format!("https://{}/_apis/projectCollections?{V}", a.host),
                    None,
                )
                .await?;
            roots.extend(
                arr(&cols["value"])
                    .iter()
                    .map(|c| format!("https://{}/{}", a.host, s(&c["name"]))),
            );
        }
        let mut out = Vec::new();
        for root in roots {
            let Ok(v) = self
                .account_request(
                    a,
                    token,
                    Method::GET,
                    &format!("{root}/_apis/git/repositories?{V}"),
                    None,
                )
                .await
            else {
                continue;
            };
            out.extend(arr(&v["value"]).iter().map(|r| RemoteRepoSummary {
                full_name: format!("{}/{}", s(&r["project"]["name"]), s(&r["name"])),
                description: None,
                private: r["project"]["visibility"].as_str() != Some("public"),
                clone_url: s(&r["remoteUrl"]),
                updated_at: String::new(),
                stars: 0,
            }));
        }
        Ok(out)
    }

    async fn create_repo(
        &self,
        a: &Account,
        token: &str,
        repo: &NewRepo,
    ) -> Result<(String, String)> {
        let owner = repo.org.clone().ok_or_else(|| {
            Error::Other("Enter the collection and project as Collection/Project.".into())
        })?;
        let project = self
            .account_request(
                a,
                token,
                Method::GET,
                &format!(
                    "https://{}/{}/_apis/projects/{}?{V}",
                    a.host,
                    collection(&owner),
                    owner.rsplit('/').next().unwrap_or("")
                ),
                None,
            )
            .await?;
        let v = self
            .account_request(
                a,
                token,
                Method::POST,
                &format!("https://{}/{owner}/_apis/git/repositories?{V}", a.host),
                Some(json!({ "name": repo.name, "project": { "id": project["id"] } })),
            )
            .await?;
        Ok((s(&v["remoteUrl"]), s(&v["webUrl"])))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn target() -> Target {
        Target {
            provider: Provider::Azure,
            api: "https://tfs.corp".into(),
            owner: "DefaultCollection/Shop".into(),
            name: "api".into(),
            token: None,
            account: None,
            host: "tfs.corp".into(),
            web_url: "https://tfs.corp/DefaultCollection/Shop/_git/api".into(),
        }
    }

    #[test]
    fn owners_from_remotes() {
        let a = Azure;
        assert_eq!(
            a.owner_from_remote("DefaultCollection/Shop/_git"),
            "DefaultCollection/Shop"
        );
        assert_eq!(a.owner_from_remote("v3/acme/Shop"), "acme/Shop");
        assert_eq!(
            collection("tfs/DefaultCollection/Shop"),
            "tfs/DefaultCollection"
        );
    }

    #[test]
    fn parses_pull_requests() {
        let v = json!({ "value": [{
            "pullRequestId": 42, "title": "Checkout", "status": "active", "isDraft": true,
            "createdBy": { "uniqueName": "CORP\\dev" }, "sourceRefName": "refs/heads/feature/checkout",
            "targetRefName": "refs/heads/main", "creationDate": "2026-11-01T10:00:00Z",
            "labels": [{ "name": "ui" }]
        }]});
        let p = parse_pulls(&target(), &v);
        assert_eq!(
            (p[0].number, p[0].state.as_str(), p[0].draft),
            (42, "open", true)
        );
        assert_eq!(
            (p[0].head.as_str(), p[0].base.as_str()),
            ("feature/checkout", "main")
        );
        assert_eq!(
            p[0].url,
            "https://tfs.corp/DefaultCollection/Shop/_git/api/pullrequest/42"
        );
    }

    #[test]
    fn maps_build_results() {
        assert_eq!(
            build_state("completed", Some("succeeded")).1.as_deref(),
            Some("success")
        );
        assert_eq!(build_state("inProgress", None).0, "in_progress");
    }
}
