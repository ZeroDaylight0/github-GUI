//! Commands behind safe operations, Git Doctor, bisect, task workspaces and the diff
//! viewer. Thin wrappers: the work is in `git/` and runs off the UI thread.

use std::path::PathBuf;

use serde::Serialize;
use tauri::State;

use crate::accounts::Accounts;
use crate::error::{Error, Result};
use crate::git::{bisect, blobs, doctor, safety, shell, workspaces};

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
pub async fn safety_preview(
    path: PathBuf,
    operation: safety::Operation,
) -> Result<safety::Preview> {
    blocking(move || safety::preview(&path, &operation)).await
}

#[tauri::command]
pub async fn safety_guard(path: PathBuf, operation: safety::Operation) -> Result<Option<String>> {
    blocking(move || safety::guard(&path, &operation)).await
}

#[tauri::command]
pub async fn safety_points(path: PathBuf) -> Result<Vec<safety::RecoveryPoint>> {
    blocking(move || safety::list(&path)).await
}

#[tauri::command]
pub async fn safety_save(path: PathBuf) -> Result<Option<String>> {
    blocking(move || safety::snapshot(&path, "manual", &[])).await
}

#[tauri::command]
pub async fn safety_restore(path: PathBuf, id: String) -> Result<Vec<String>> {
    blocking(move || safety::restore(&path, &id)).await
}

#[tauri::command]
pub async fn safety_delete(path: PathBuf, id: String) -> Result<()> {
    blocking(move || safety::delete(&path, &id)).await
}

fn signed_in(state: &Accounts) -> Vec<String> {
    state.hosts()
}

#[tauri::command]
pub async fn doctor_run(state: State<'_, Accounts>, path: PathBuf) -> Result<doctor::Report> {
    let hosts = signed_in(&state);
    blocking(move || doctor::examine(&path, &hosts)).await
}

#[tauri::command]
pub async fn doctor_fix(state: State<'_, Accounts>, path: PathBuf, key: String) -> Result<()> {
    let hosts = signed_in(&state);
    blocking(move || doctor::apply(&path, &key, &hosts)).await
}

#[tauri::command]
pub async fn bisect_state(path: PathBuf) -> Result<bisect::State> {
    blocking(move || bisect::state(&path)).await
}

#[tauri::command]
pub async fn bisect_start(path: PathBuf, bad: String, good: String) -> Result<bisect::State> {
    blocking(move || bisect::start(&path, &bad, &good)).await
}

#[tauri::command]
pub async fn bisect_mark(path: PathBuf, mark: bisect::Mark) -> Result<bisect::State> {
    blocking(move || bisect::mark(&path, mark)).await
}

#[tauri::command]
pub async fn bisect_reset(path: PathBuf) -> Result<()> {
    blocking(move || bisect::reset(&path)).await
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AutoStep {
    result: shell::ShellResult,
    /// `None` when the command could not judge this commit and the search should stop.
    mark: Option<bisect::Mark>,
    state: bisect::State,
}

/// One automatic step: run the test on the current commit and mark it by the exit code.
#[tauri::command]
pub async fn bisect_test(path: PathBuf, command: String, run_id: String) -> Result<AutoStep> {
    blocking(move || {
        let result = shell::run(&path, &command, &run_id)?;
        let mark = bisect::mark_for_exit(result.code);
        let state = match mark {
            Some(m) => bisect::mark(&path, m)?,
            None => bisect::state(&path)?,
        };
        Ok(AutoStep {
            result,
            mark,
            state,
        })
    })
    .await
}

#[tauri::command]
pub fn command_cancel(run_id: String) {
    shell::cancel(&run_id);
}

#[tauri::command]
pub async fn workspace_list(path: PathBuf) -> Result<Vec<workspaces::Workspace>> {
    blocking(move || workspaces::list(&path)).await
}

#[tauri::command]
pub async fn workspace_create(
    path: PathBuf,
    name: String,
    base: String,
) -> Result<workspaces::Workspace> {
    blocking(move || workspaces::create(&path, &name, &base)).await
}

#[tauri::command]
pub async fn workspace_diff(
    path: PathBuf,
    branch: String,
    file: String,
) -> Result<crate::git::history::Diff> {
    blocking(move || workspaces::diff(&path, &branch, &file)).await
}

#[tauri::command]
pub async fn workspace_take(path: PathBuf, branch: String, files: Vec<String>) -> Result<()> {
    blocking(move || workspaces::take(&path, &branch, &files)).await
}

#[tauri::command]
pub async fn workspace_remove(path: PathBuf, branch: String, delete_branch: bool) -> Result<()> {
    blocking(move || workspaces::remove(&path, &branch, delete_branch)).await
}

#[tauri::command]
pub async fn workspace_test(
    path: PathBuf,
    branch: String,
    command: String,
    run_id: String,
) -> Result<shell::ShellResult> {
    blocking(move || {
        let dir = workspaces::folder(&path, &branch)?;
        shell::run(&dir, &command, &run_id)
    })
    .await
}

/// Opens a terminal in the workspace and starts the user's command there.
#[tauri::command]
pub async fn workspace_start(path: PathBuf, branch: String, command: String) -> Result<()> {
    blocking(move || {
        let dir = workspaces::folder(&path, &branch)?;
        crate::system::terminal_with(&dir, &command)
    })
    .await
}

#[tauri::command]
pub async fn blob_pair(
    path: PathBuf,
    file: String,
    old_file: Option<String>,
    oid: Option<String>,
) -> Result<blobs::Pair> {
    blocking(move || blobs::pair(&path, &file, old_file.as_deref(), oid.as_deref())).await
}

#[tauri::command]
pub async fn diff_ignoring_space(
    path: PathBuf,
    file: String,
    oid: Option<String>,
) -> Result<crate::git::history::Diff> {
    blocking(move || blobs::diff_ignoring_space(&path, &file, oid.as_deref())).await
}
