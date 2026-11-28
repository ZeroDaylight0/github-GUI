use std::path::PathBuf;

use crate::error::Result;
use crate::git::{commit, files, repo, runner, status};

#[tauri::command]
pub fn git_info() -> Option<runner::GitBinary> {
    runner::git_binary().cloned()
}

#[tauri::command]
pub async fn repo_open(path: PathBuf) -> Result<repo::RepoInfo> {
    tauri::async_runtime::spawn_blocking(move || repo::inspect(&path))
        .await
        .map_err(|e| crate::error::Error::Other(e.to_string()))?
}

#[tauri::command]
pub async fn repo_init(path: PathBuf, default_branch: Option<String>) -> Result<repo::RepoInfo> {
    let branch = default_branch.unwrap_or_else(|| "main".into());
    tauri::async_runtime::spawn_blocking(move || repo::init(&path, &branch))
        .await
        .map_err(|e| crate::error::Error::Other(e.to_string()))?
}

#[tauri::command]
pub async fn repo_status(path: PathBuf) -> Result<status::Status> {
    tauri::async_runtime::spawn_blocking(move || status::status(&path))
        .await
        .map_err(|e| crate::error::Error::Other(e.to_string()))?
}

#[tauri::command]
pub async fn repo_files(path: PathBuf) -> Result<Vec<String>> {
    tauri::async_runtime::spawn_blocking(move || files::list(&path))
        .await
        .map_err(|e| crate::error::Error::Other(e.to_string()))?
}

#[tauri::command]
pub async fn repo_commit(
    path: PathBuf,
    plans: Vec<commit::CommitPlan>,
) -> Result<Vec<commit::CommitResult>> {
    tauri::async_runtime::spawn_blocking(move || commit::commit_many(&path, &plans))
        .await
        .map_err(|e| crate::error::Error::Other(e.to_string()))?
}
