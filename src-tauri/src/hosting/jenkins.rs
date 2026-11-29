//! Jenkins builds next to the hosting service's own CI runs.
//!
//! A repository points at a Jenkins job with `grafit.jenkins.url` (and `grafit.jenkins.user`)
//! in its local git config; the API token lives in the OS keychain. A multibranch project
//! URL works too: the job named after the current branch is used.

use std::path::Path;

use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

use super::http::{self, s};
use super::{RunJob, WorkflowRun};
use crate::error::{Error, Result};
use crate::git::runner::{run, run_raw};

/// Jenkins build ids are offset so they never collide with the hosting service's run ids
/// (still exact as JavaScript numbers).
pub const ID_BASE: u64 = 1 << 50;
const KEYRING_SERVICE: &str = "Grafit";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JenkinsConfig {
    pub url: String,
    pub user: String,
    pub has_token: bool,
}

fn local(repo: &Path, key: &str) -> Option<String> {
    run_raw(repo, &["config", "--local", "--get", key])
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|v| !v.is_empty())
}

fn entry(url: &str, user: &str) -> Result<keyring::Entry> {
    let host = url
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .split('/')
        .next()
        .unwrap_or("");
    keyring::Entry::new(KEYRING_SERVICE, &format!("jenkins:{host}:{user}"))
        .map_err(|e| Error::Other(e.to_string()))
}

pub fn config(repo: &Path) -> Option<JenkinsConfig> {
    let url = local(repo, "grafit.jenkins.url")?;
    let user = local(repo, "grafit.jenkins.user").unwrap_or_default();
    let has_token = entry(&url, &user)
        .and_then(|e| e.get_password().map_err(|e| Error::Other(e.to_string())))
        .is_ok();
    Some(JenkinsConfig {
        url,
        user,
        has_token,
    })
}

fn normalize(url: &str) -> Result<String> {
    let url = url.trim().trim_end_matches('/');
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err(Error::Other(
            "Paste the job's address, for example https://ci.example.com/job/shop-api".into(),
        ));
    }
    // A pasted build or page address points into the job: keep the job itself.
    let mut url = url.to_string();
    for suffix in ["/configure", "/lastBuild", "/console", "/api/json"] {
        if let Some(i) = url.find(suffix) {
            url.truncate(i);
        }
    }
    Ok(url)
}

struct Conn {
    url: String,
    user: String,
    token: Option<String>,
}

impl Conn {
    fn for_repo(repo: &Path) -> Result<Option<Self>> {
        let Some(c) = config(repo) else {
            return Ok(None);
        };
        let token = entry(&c.url, &c.user)?.get_password().ok();
        Ok(Some(Conn {
            url: c.url,
            user: c.user,
            token,
        }))
    }

    async fn get(&self, url: &str) -> Result<reqwest::Response> {
        let mut req = http::client()?.request(Method::GET, url);
        if let Some(t) = &self.token {
            req = req.basic_auth(&self.user, Some(t));
        }
        let host = self.url.split('/').nth(2).unwrap_or("Jenkins").to_string();
        let resp = req.send().await.map_err(|e| http::unreachable(&host, e))?;
        match resp.status().as_u16() {
            401 | 403 => Err(Error::Other(format!(
                "Jenkins at {host} refused access. Check the user and API token in Tools → Jenkins."
            ))),
            404 => Err(Error::Other(format!(
                "Jenkins at {host} has no such job or build. Check the job address in Tools → Jenkins."
            ))),
            _ => Ok(resp),
        }
    }

    async fn json(&self, url: &str) -> Result<Value> {
        let host = self.url.split('/').nth(2).unwrap_or("Jenkins").to_string();
        http::check(self.get(url).await?, &host).await
    }

    /// The job to read builds from: the job itself, or in a multibranch project the
    /// current branch's job.
    async fn job(&self, branch: Option<&str>) -> Result<String> {
        let v = self
            .json(&format!("{}/api/json?tree=jobs[name,url]", self.url))
            .await?;
        let Some(jobs) = v["jobs"].as_array().filter(|j| !j.is_empty()) else {
            return Ok(self.url.clone());
        };
        let want = branch.unwrap_or("main");
        let pick = |name: &str| {
            jobs.iter()
                .find(|j| j["name"].as_str().map(urlencoding_decode).as_deref() == Some(name))
        };
        let found = pick(want)
            .or_else(|| pick("main"))
            .or_else(|| pick("master"));
        found
            .and_then(|j| j["url"].as_str())
            .map(|u| u.trim_end_matches('/').to_string())
            .ok_or_else(|| {
                Error::Other(format!(
                    "This Jenkins project has no job for the branch {want}."
                ))
            })
    }
}

/// Jenkins shows branch jobs with `/` encoded as `%2F`.
fn urlencoding_decode(s: &str) -> String {
    s.replace("%2F", "/").replace("%2f", "/")
}

fn status(b: &Value) -> (String, Option<String>) {
    if b["building"].as_bool().unwrap_or(false) {
        return ("in_progress".into(), None);
    }
    let c = match b["result"].as_str() {
        Some("SUCCESS") => "success",
        Some("FAILURE") => "failure",
        Some("UNSTABLE") => "failure",
        Some("ABORTED") | Some("NOT_BUILT") => "cancelled",
        _ => "neutral",
    };
    ("completed".into(), Some(c.into()))
}

pub fn parse_builds(v: &Value, job_name: &str) -> Vec<WorkflowRun> {
    http::arr(&v["builds"])
        .iter()
        .map(|b| {
            let (status, conclusion) = status(b);
            let rev = b["actions"]
                .as_array()
                .and_then(|a| a.iter().find(|x| x["lastBuiltRevision"].is_object()))
                .map(|x| &x["lastBuiltRevision"]);
            let sha = rev.map(|r| s(&r["SHA1"])).unwrap_or_default();
            let branch = rev
                .and_then(|r| r["branch"][0]["name"].as_str())
                .map(|n| n.rsplit('/').next().unwrap_or(n).to_string())
                .unwrap_or_default();
            WorkflowRun {
                id: ID_BASE + b["number"].as_u64().unwrap_or(0),
                name: format!("Jenkins · {job_name}"),
                title: b["displayName"].as_str().unwrap_or("").to_string(),
                branch,
                event: "jenkins".into(),
                status,
                conclusion,
                sha: sha.chars().take(7).collect(),
                created_at: http::millis_to_rfc3339(b["timestamp"].as_i64().unwrap_or(0)),
                url: s(&b["url"]),
            }
        })
        .collect()
}

fn current_branch(repo: &Path) -> Option<String> {
    run(repo, &["symbolic-ref", "--short", "-q", "HEAD"])
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

pub async fn builds(repo: &Path) -> Result<Option<Vec<WorkflowRun>>> {
    let Some(c) = Conn::for_repo(repo)? else {
        return Ok(None);
    };
    let job = c.job(current_branch(repo).as_deref()).await?;
    let tree = "builds[number,result,building,timestamp,url,displayName,actions[lastBuiltRevision[SHA1,branch[name]]]]{0,30}";
    let v = c.json(&format!("{job}/api/json?tree={tree}")).await?;
    let name = job
        .rsplit("/job/")
        .next()
        .map(urlencoding_decode)
        .unwrap_or_default();
    Ok(Some(parse_builds(&v, &name)))
}

/// A Jenkins build is one console log.
pub async fn jobs(repo: &Path, run_id: u64) -> Result<Vec<RunJob>> {
    let c =
        Conn::for_repo(repo)?.ok_or_else(|| Error::Other("Jenkins is not set up here.".into()))?;
    let job = c.job(current_branch(repo).as_deref()).await?;
    let n = run_id - ID_BASE;
    let b = c
        .json(&format!("{job}/{n}/api/json?tree=building,result"))
        .await?;
    let (status, conclusion) = status(&b);
    Ok(vec![RunJob {
        id: n,
        name: "Console".into(),
        status,
        conclusion,
    }])
}

pub async fn log(repo: &Path, run_id: u64) -> Result<String> {
    let c =
        Conn::for_repo(repo)?.ok_or_else(|| Error::Other("Jenkins is not set up here.".into()))?;
    let job = c.job(current_branch(repo).as_deref()).await?;
    let host = c.url.split('/').nth(2).unwrap_or("Jenkins").to_string();
    http::check_text(
        c.get(&format!("{job}/{}/consoleText", run_id - ID_BASE))
            .await?,
        &host,
    )
    .await
}

#[tauri::command]
pub fn jenkins_config(path: std::path::PathBuf) -> Option<JenkinsConfig> {
    config(&path)
}

/// Saves the job address and user for this repository and the token in the keychain,
/// after checking that Jenkins answers. An empty address removes the setup.
#[tauri::command]
pub async fn jenkins_configure(
    path: std::path::PathBuf,
    url: String,
    user: String,
    token: Option<String>,
) -> Result<Option<JenkinsConfig>> {
    if url.trim().is_empty() {
        if let Some(c) = config(&path) {
            let _ = entry(&c.url, &c.user).map(|e| e.delete_credential());
        }
        let _ = run_raw(
            &path,
            &["config", "--local", "--remove-section", "grafit.jenkins"],
        );
        return Ok(None);
    }
    let url = normalize(&url)?;
    let user = user.trim().to_string();
    let token = match token
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty())
    {
        Some(t) => Some(t),
        None => entry(&url, &user)?.get_password().ok(),
    };
    let conn = Conn {
        url: url.clone(),
        user: user.clone(),
        token: token.clone(),
    };
    conn.json(&format!("{url}/api/json?tree=name")).await?;
    run(&path, &["config", "--local", "grafit.jenkins.url", &url])?;
    run(&path, &["config", "--local", "grafit.jenkins.user", &user])?;
    if let Some(t) = token {
        entry(&url, &user)?
            .set_password(&t)
            .map_err(|e| Error::Other(e.to_string()))?;
    }
    Ok(config(&path))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn builds_from_the_jenkins_api() {
        let v = json!({"builds": [
            {"number": 42, "result": null, "building": true, "timestamp": 1_700_000_000_000i64,
             "url": "https://ci/job/app/42/", "displayName": "#42", "actions": []},
            {"number": 41, "result": "UNSTABLE", "building": false, "timestamp": 1_699_000_000_000i64,
             "url": "https://ci/job/app/41/", "displayName": "#41",
             "actions": [{}, {"lastBuiltRevision": {"SHA1": "abcdef0123", "branch": [{"name": "origin/feature/x"}]}}]}
        ]});
        let runs = parse_builds(&v, "app");
        assert_eq!(runs[0].id, ID_BASE + 42);
        assert_eq!(
            (runs[0].status.as_str(), runs[0].conclusion.as_deref()),
            ("in_progress", None)
        );
        assert_eq!(runs[1].conclusion.as_deref(), Some("failure"));
        assert_eq!(
            (runs[1].sha.as_str(), runs[1].branch.as_str()),
            ("abcdef0", "x")
        );
        assert_eq!(runs[1].name, "Jenkins · app");
    }

    #[test]
    fn job_addresses_are_cleaned_up() {
        assert_eq!(
            normalize("https://ci.example.com/job/app/").unwrap(),
            "https://ci.example.com/job/app"
        );
        assert_eq!(
            normalize("https://ci/job/app/lastBuild/console").unwrap(),
            "https://ci/job/app"
        );
        assert!(normalize("ci/job/app").is_err());
        assert_eq!(urlencoding_decode("feature%2Fx"), "feature/x");
    }

    /// A Jenkins stand-in on a local port: the job API, one build and its console.
    #[test]
    fn reads_builds_and_console_from_a_server() {
        use std::io::{Read, Write};
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!(
            "http://127.0.0.1:{}/job/app",
            l.local_addr().unwrap().port()
        );
        let server = std::thread::spawn(move || {
            let mut auth = vec![];
            for _ in 0..3 {
                let (mut s, _) = l.accept().unwrap();
                let mut buf = [0u8; 4096];
                let n = s.read(&mut buf).unwrap();
                let req = String::from_utf8_lossy(&buf[..n]).to_string();
                auth.push(req.to_ascii_lowercase().contains("authorization: basic"));
                let path = req.split_whitespace().nth(1).unwrap_or("").to_string();
                let body = if path.contains("tree=jobs") {
                    r#"{"jobs":[]}"#.to_string()
                } else if path.contains("tree=builds") {
                    r##"{"builds":[{"number":7,"result":"SUCCESS","building":false,"timestamp":0,"url":"u","displayName":"#7"}]}"##.to_string()
                } else {
                    "Started\nFinished: SUCCESS\n".to_string()
                };
                let head = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                s.write_all(head.as_bytes()).unwrap();
                s.write_all(body.as_bytes()).unwrap();
            }
            auth
        });
        let dir = tempfile::tempdir().unwrap();
        run(dir.path(), &["init", "-q"]).unwrap();
        run(dir.path(), &["config", "grafit.jenkins.url", &base]).unwrap();
        run(dir.path(), &["config", "grafit.jenkins.user", "ci-bot"]).unwrap();
        let conn = Conn {
            url: base.clone(),
            user: "ci-bot".into(),
            token: Some("t0k".into()),
        };
        tauri::async_runtime::block_on(async {
            let job = conn.job(Some("main")).await.unwrap();
            assert_eq!(job, base);
            let v = conn
                .json(&format!("{job}/api/json?tree=builds"))
                .await
                .unwrap();
            assert_eq!(
                parse_builds(&v, "app")[0].conclusion.as_deref(),
                Some("success")
            );
            let r = conn.get(&format!("{job}/7/consoleText")).await.unwrap();
            assert!(r.text().await.unwrap().contains("Finished: SUCCESS"));
        });
        assert_eq!(server.join().unwrap(), vec![true, true, true]);
    }
}
