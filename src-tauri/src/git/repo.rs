use std::path::{Path, PathBuf};

use serde::Serialize;

use super::runner::{run, run_raw};
use crate::error::{Error, Result};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Remote {
    pub name: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RepoInfo {
    /// The folder the user picked.
    pub path: PathBuf,
    pub name: String,
    /// The folder is the root of a git repository.
    pub is_repo: bool,
    /// The folder sits inside a repository that starts higher up.
    pub parent_repo: Option<PathBuf>,
    pub remotes: Vec<Remote>,
}

fn folder_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string())
}

fn same_path(a: &Path, b: &Path) -> bool {
    match (dunce::canonicalize(a), dunce::canonicalize(b)) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}

pub fn remotes(repo: &Path) -> Result<Vec<Remote>> {
    let out = run(repo, &["remote", "-v"])?;
    let mut list: Vec<Remote> = Vec::new();
    for line in out.lines() {
        let mut parts = line.split_whitespace();
        if let (Some(name), Some(url), Some("(push)")) = (parts.next(), parts.next(), parts.next())
        {
            list.push(Remote {
                name: name.to_string(),
                url: url.to_string(),
            });
        }
    }
    Ok(list)
}

pub fn inspect(path: &Path) -> Result<RepoInfo> {
    if !path.is_dir() {
        return Err(Error::Other(format!(
            "Folder not found: {}",
            path.display()
        )));
    }
    let top = run_raw(path, &["rev-parse", "--show-toplevel"])?;
    let toplevel = top
        .status
        .success()
        .then(|| PathBuf::from(String::from_utf8_lossy(&top.stdout).trim()));

    let is_repo = toplevel.as_deref().is_some_and(|t| same_path(t, path));
    let parent_repo = toplevel.filter(|_| !is_repo);
    let remotes = if is_repo { remotes(path)? } else { Vec::new() };

    Ok(RepoInfo {
        path: path.to_path_buf(),
        name: folder_name(path),
        is_repo,
        parent_repo,
        remotes,
    })
}

pub fn init(path: &Path, default_branch: &str) -> Result<RepoInfo> {
    run(path, &["init", "-b", default_branch])?;
    inspect(path)
}
