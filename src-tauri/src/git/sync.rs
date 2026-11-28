//! Fetch, pull and push. Credentials come in as environment variables built by
//! [`auth_env`], so a token never appears on the command line or in the command log.

use std::path::Path;

use serde::{Deserialize, Serialize};

use super::runner::{run, run_env, run_raw};
use crate::error::{Error, Result};

/// Git config passed through `GIT_CONFIG_*`: disables other credential helpers for this
/// call and sends the token as a Basic auth header to `host` only.
pub fn auth_env(host: &str, login: &str, token: &str) -> Vec<(String, String)> {
    use base64::Engine;
    let basic = base64::engine::general_purpose::STANDARD.encode(format!("{login}:{token}"));
    vec![
        ("GIT_CONFIG_COUNT".into(), "2".into()),
        ("GIT_CONFIG_KEY_0".into(), "credential.helper".into()),
        ("GIT_CONFIG_VALUE_0".into(), String::new()),
        (
            "GIT_CONFIG_KEY_1".into(),
            format!("http.https://{host}/.extraheader"),
        ),
        (
            "GIT_CONFIG_VALUE_1".into(),
            format!("AUTHORIZATION: basic {basic}"),
        ),
    ]
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum PullMode {
    /// Only fast-forward; never creates a merge commit.
    FfOnly,
    Merge,
    Rebase,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncResult {
    /// Human-readable summary from git (its progress output goes to stderr).
    pub output: String,
}

/// Remote the current branch talks to: its upstream's remote, else `origin`, else the first one.
pub fn current_remote(repo: &Path) -> Result<Option<String>> {
    let out = run_raw(
        repo,
        &["rev-parse", "--abbrev-ref", "--symbolic-full-name", "@{u}"],
    )?;
    if out.status.success() {
        let up = String::from_utf8_lossy(&out.stdout).trim().to_string();
        let remotes = run(repo, &["remote"])?;
        // Upstream "origin/feature/x": the longest remote name that prefixes it wins.
        if let Some(r) = remotes
            .lines()
            .filter(|r| up.starts_with(&format!("{r}/")))
            .max_by_key(|r| r.len())
        {
            return Ok(Some(r.to_string()));
        }
    }
    let remotes = run(repo, &["remote"])?;
    let list: Vec<&str> = remotes.lines().collect();
    Ok(list
        .iter()
        .find(|r| **r == "origin")
        .or(list.first())
        .map(|r| r.to_string()))
}

fn need_remote(repo: &Path) -> Result<String> {
    current_remote(repo)?.ok_or_else(|| {
        Error::Other("This repository has no remote yet. Publish it or add a remote first.".into())
    })
}

fn summary(out: std::process::Output) -> Result<SyncResult> {
    let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if !out.status.success() {
        return Err(Error::Git(explain(&stderr)));
    }
    let text = [stdout, stderr]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("\n");
    Ok(SyncResult { output: text })
}

/// Adds a plain-language hint to the git errors people hit most often.
pub fn explain(stderr: &str) -> String {
    let lower = stderr.to_ascii_lowercase();
    let hint = if lower.contains("non-fast-forward") || lower.contains("fetch first") {
        Some("The remote has commits you do not have yet. Pull first, then push again.")
    } else if lower.contains("not possible to fast-forward") || lower.contains("diverging branches")
    {
        Some("Your branch and the remote both have new commits. Pull with merge or rebase.")
    } else if lower.contains("authentication failed")
        || lower.contains("could not read username")
        || lower.contains("terminal prompts disabled")
        || lower.contains("403")
    {
        Some(
            "Sign-in failed. Add an account for this server in Settings → Accounts, or check the token's permissions.",
        )
    } else if lower.contains("could not resolve host") {
        Some("The server could not be reached. Check your internet connection or proxy.")
    } else if lower.contains("would be overwritten") {
        Some("You have local changes in the same files. Commit or stash them first.")
    } else {
        None
    };
    match hint {
        Some(h) => format!("{h}\n\n{stderr}"),
        None => stderr.to_string(),
    }
}

pub fn fetch(repo: &Path, envs: &[(String, String)]) -> Result<SyncResult> {
    let remote = need_remote(repo)?;
    let out = super::runner::run_raw_env(repo, &["fetch", "--prune", "--tags", &remote], envs)?;
    summary(out)
}

pub fn pull(repo: &Path, mode: PullMode, envs: &[(String, String)]) -> Result<SyncResult> {
    need_remote(repo)?;
    let flag = match mode {
        PullMode::FfOnly => "--ff-only",
        PullMode::Merge => "--no-rebase",
        PullMode::Rebase => "--rebase",
    };
    let out = super::runner::run_raw_env(repo, &["pull", flag], envs)?;
    summary(out)
}

pub fn push(
    repo: &Path,
    force_with_lease: bool,
    tags: bool,
    envs: &[(String, String)],
) -> Result<SyncResult> {
    let remote = need_remote(repo)?;
    let has_upstream = run_raw(repo, &["rev-parse", "--abbrev-ref", "@{u}"])?
        .status
        .success();
    let mut args = vec!["push"];
    if force_with_lease {
        args.push("--force-with-lease");
    }
    if tags {
        args.push("--follow-tags");
    }
    if has_upstream {
        let out = super::runner::run_raw_env(repo, &args, envs)?;
        return summary(out);
    }
    // First push of a new branch: publish it and remember the upstream.
    args.extend(["-u", remote.as_str(), "HEAD"]);
    let out = super::runner::run_raw_env(repo, &args, envs)?;
    summary(out)
}

pub fn push_tag(repo: &Path, tag: &str, envs: &[(String, String)]) -> Result<SyncResult> {
    if tag.starts_with('-') || tag.is_empty() {
        return Err(Error::Other(format!("Invalid tag name: {tag}")));
    }
    let remote = need_remote(repo)?;
    let refspec = format!("refs/tags/{tag}");
    run_env(repo, &["push", &remote, &refspec], envs).map(|output| SyncResult { output })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn init(p: &Path) {
        run(p, &["init", "-q", "-b", "main"]).unwrap();
        run(p, &["config", "user.name", "T"]).unwrap();
        run(p, &["config", "user.email", "t@x"]).unwrap();
        run(p, &["config", "commit.gpgsign", "false"]).unwrap();
    }

    #[test]
    fn push_fetch_pull_between_local_repos() {
        let server = tempfile::tempdir().unwrap();
        run(server.path(), &["init", "-q", "--bare", "-b", "main"]).unwrap();
        let url = server.path().to_string_lossy().to_string();

        let a = tempfile::tempdir().unwrap();
        init(a.path());
        assert!(push(a.path(), false, false, &[]).is_err(), "no remote yet");
        run(a.path(), &["remote", "add", "origin", &url]).unwrap();
        fs::write(a.path().join("f"), "1").unwrap();
        run(a.path(), &["add", "."]).unwrap();
        run(a.path(), &["commit", "-q", "-m", "one"]).unwrap();
        push(a.path(), false, false, &[]).unwrap();
        assert_eq!(current_remote(a.path()).unwrap().as_deref(), Some("origin"));

        let b = tempfile::tempdir().unwrap();
        run(b.path(), &["clone", "-q", &url, "."]).unwrap();
        run(b.path(), &["config", "user.name", "T"]).unwrap();
        run(b.path(), &["config", "user.email", "t@x"]).unwrap();

        fs::write(a.path().join("f"), "2").unwrap();
        run(a.path(), &["commit", "-q", "-am", "two"]).unwrap();
        push(a.path(), false, false, &[]).unwrap();

        fetch(b.path(), &[]).unwrap();
        pull(b.path(), PullMode::FfOnly, &[]).unwrap();
        let subject = run(b.path(), &["log", "-1", "--format=%s"]).unwrap();
        assert_eq!(subject.trim(), "two");
    }

    #[test]
    fn auth_env_scopes_header_to_host() {
        let env = auth_env("github.com", "me", "secret");
        assert!(
            env.iter().any(
                |(k, v)| k == "GIT_CONFIG_KEY_1" && v == "http.https://github.com/.extraheader"
            )
        );
        assert!(
            env.iter().all(|(_, v)| !v.contains("secret")),
            "token is base64-encoded, never raw"
        );
    }

    #[test]
    fn explains_common_errors() {
        assert!(
            explain("! [rejected] main -> main (non-fast-forward)")
                .starts_with("The remote has commits")
        );
        assert_eq!(explain("something else"), "something else");
    }
}
