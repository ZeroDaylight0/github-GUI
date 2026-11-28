use std::path::Path;

use serde::{Deserialize, Serialize};

use super::runner::{run, run_with_stdin};
use crate::error::{Error, Result};

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommitPlan {
    pub message: String,
    pub description: Option<String>,
    pub files: Vec<String>,
    /// Replace the last commit instead of adding a new one.
    #[serde(default)]
    pub amend: bool,
    /// Commit exactly what is staged (hunks staged in the diff view) and ignore `files`.
    #[serde(default)]
    pub staged_only: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CommitResult {
    pub oid: String,
    pub message: String,
    pub files: usize,
}

fn pathspec(files: &[String]) -> Vec<u8> {
    let mut buf = Vec::new();
    for f in files {
        buf.extend_from_slice(f.as_bytes());
        buf.push(0);
    }
    buf
}

/// Stages exactly `plan.files` (including deletions) and commits only them,
/// leaving anything else the user had staged untouched.
pub fn commit_one(repo: &Path, plan: &CommitPlan) -> Result<CommitResult> {
    let message = plan.message.trim();
    if message.is_empty() {
        return Err(Error::Other("Commit message is empty".into()));
    }
    if plan.staged_only {
        let mut args = vec!["commit", "-m", message];
        let description = plan.description.as_deref().map(str::trim).unwrap_or("");
        if !description.is_empty() {
            args.extend(["-m", description]);
        }
        if plan.amend {
            args.push("--amend");
        }
        run(repo, &args)?;
        let oid = run(repo, &["rev-parse", "HEAD"])?.trim().to_string();
        let n = run(repo, &["show", "--name-only", "--format=", "HEAD"])?
            .lines()
            .filter(|l| !l.is_empty())
            .count();
        return Ok(CommitResult {
            oid,
            message: message.to_string(),
            files: n,
        });
    }
    if plan.files.is_empty() && !plan.amend {
        return Err(Error::Other("No files selected for the commit".into()));
    }

    let spec = pathspec(&plan.files);
    run_with_stdin(
        repo,
        &["add", "-A", "--pathspec-from-file=-", "--pathspec-file-nul"],
        &spec,
    )?;

    let mut args = vec!["commit", "-m", message];
    let description = plan.description.as_deref().map(str::trim).unwrap_or("");
    if !description.is_empty() {
        args.extend(["-m", description]);
    }
    if plan.amend {
        args.push("--amend");
    }
    if plan.files.is_empty() {
        // Amend only the message.
        args.push("--only");
        run(repo, &args)?;
    } else {
        args.extend(["--pathspec-from-file=-", "--pathspec-file-nul"]);
        run_with_stdin(repo, &args, &spec)?;
    }

    let oid = run(repo, &["rev-parse", "HEAD"])?.trim().to_string();
    Ok(CommitResult {
        oid,
        message: message.to_string(),
        files: plan.files.len(),
    })
}

/// Runs several commits in order; stops at the first failure and reports what landed.
pub fn commit_many(repo: &Path, plans: &[CommitPlan]) -> Result<Vec<CommitResult>> {
    let mut done = Vec::with_capacity(plans.len());
    for (i, plan) in plans.iter().enumerate() {
        match commit_one(repo, plan) {
            Ok(r) => done.push(r),
            Err(e) => {
                return Err(Error::Other(format!(
                    "Commit {} of {} failed ({} done): {e}",
                    i + 1,
                    plans.len(),
                    done.len()
                )));
            }
        }
    }
    Ok(done)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn repo() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        run(dir.path(), &["init", "-b", "main"]).unwrap();
        run(dir.path(), &["config", "user.name", "Test"]).unwrap();
        run(dir.path(), &["config", "user.email", "test@example.com"]).unwrap();
        run(dir.path(), &["config", "commit.gpgsign", "false"]).unwrap();
        dir
    }

    fn plan(message: &str, files: &[&str]) -> CommitPlan {
        CommitPlan {
            amend: false,
            staged_only: false,
            message: message.into(),
            description: None,
            files: files.iter().map(|s| s.to_string()).collect(),
        }
    }

    #[test]
    fn commits_only_selected_files_in_separate_commits() {
        let dir = repo();
        let p = dir.path();
        fs::create_dir(p.join("src")).unwrap();
        fs::write(p.join("a.txt"), "a").unwrap();
        fs::write(p.join("src/b.txt"), "b").unwrap();
        fs::write(p.join("left out.txt"), "c").unwrap();

        let done = commit_many(
            p,
            &[plan("init: a", &["a.txt"]), plan("feat: b", &["src/b.txt"])],
        )
        .unwrap();
        assert_eq!(done.len(), 2);

        let log = run(p, &["log", "--format=%s"]).unwrap();
        assert_eq!(log.lines().collect::<Vec<_>>(), vec!["feat: b", "init: a"]);
        let status = run(p, &["status", "--porcelain", "-z"]).unwrap();
        assert_eq!(status, "?? left out.txt\0");
    }

    #[test]
    fn commits_deletions() {
        let dir = repo();
        let p = dir.path();
        fs::write(p.join("old.txt"), "x").unwrap();
        commit_one(p, &plan("add", &["old.txt"])).unwrap();
        fs::remove_file(p.join("old.txt")).unwrap();
        commit_one(p, &plan("remove", &["old.txt"])).unwrap();
        assert!(
            run(p, &["status", "--porcelain"])
                .unwrap()
                .trim()
                .is_empty()
        );
    }

    #[test]
    fn rejects_empty_message() {
        let dir = repo();
        assert!(commit_one(dir.path(), &plan("  ", &["a"])).is_err());
    }
}
