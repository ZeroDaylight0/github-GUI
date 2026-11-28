use std::path::PathBuf;

use crate::error::{Error, Result};
use crate::git::{branches, cmdlog, commit, files, history, repo, runner, stash, status};

/// Runs blocking git work off the async runtime so the UI never waits on the main thread.
async fn blocking<T, F>(f: F) -> Result<T>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T> + Send + 'static,
{
    tauri::async_runtime::spawn_blocking(f)
        .await
        .map_err(|e| Error::Other(e.to_string()))?
}

#[tauri::command]
pub fn git_info() -> Option<runner::GitBinary> {
    runner::git_binary().cloned()
}

#[tauri::command]
pub async fn repo_open(path: PathBuf) -> Result<repo::RepoInfo> {
    blocking(move || repo::inspect(&path)).await
}

#[tauri::command]
pub async fn repo_init(path: PathBuf, default_branch: Option<String>) -> Result<repo::RepoInfo> {
    let branch = default_branch.unwrap_or_else(|| "main".into());
    blocking(move || repo::init(&path, &branch)).await
}

#[tauri::command]
pub async fn repo_clone(url: String, parent: PathBuf) -> Result<repo::RepoInfo> {
    blocking(move || repo::clone(&url, &parent)).await
}

#[tauri::command]
pub async fn repo_status(path: PathBuf) -> Result<status::Status> {
    blocking(move || status::status(&path)).await
}

#[tauri::command]
pub async fn repo_files(path: PathBuf) -> Result<Vec<String>> {
    blocking(move || files::list(&path)).await
}

#[tauri::command]
pub async fn repo_commit(
    path: PathBuf,
    plans: Vec<commit::CommitPlan>,
) -> Result<Vec<commit::CommitResult>> {
    blocking(move || commit::commit_many(&path, &plans)).await
}

#[tauri::command]
pub async fn repo_log(path: PathBuf, limit: Option<u32>) -> Result<Vec<history::Commit>> {
    blocking(move || history::log(&path, limit.unwrap_or(400))).await
}

#[tauri::command]
pub async fn commit_files(path: PathBuf, oid: String) -> Result<Vec<history::CommitFile>> {
    blocking(move || history::commit_files(&path, &oid)).await
}

#[tauri::command]
pub async fn commit_diff(
    path: PathBuf,
    oid: String,
    file: String,
    full: Option<bool>,
) -> Result<history::Diff> {
    blocking(move || history::commit_diff(&path, &oid, &file, full.unwrap_or(false))).await
}

#[tauri::command]
pub async fn repo_branches(path: PathBuf) -> Result<Vec<branches::Branch>> {
    blocking(move || branches::list(&path)).await
}

#[tauri::command]
pub async fn branch_checkout(path: PathBuf, name: String) -> Result<()> {
    blocking(move || branches::checkout(&path, &name)).await
}

#[tauri::command]
pub async fn branch_create(path: PathBuf, name: String, checkout: bool) -> Result<()> {
    blocking(move || branches::create(&path, &name, checkout)).await
}

#[tauri::command]
pub async fn repo_stashes(path: PathBuf) -> Result<Vec<stash::Stash>> {
    blocking(move || stash::list(&path)).await
}

#[tauri::command]
pub fn git_command_log() -> Vec<cmdlog::Entry> {
    cmdlog::entries()
}

#[tauri::command]
pub async fn branch_delete(path: PathBuf, name: String, force: bool) -> Result<()> {
    blocking(move || branches::delete(&path, &name, force)).await
}
