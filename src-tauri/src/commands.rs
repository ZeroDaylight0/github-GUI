use std::path::PathBuf;

use crate::error::{Error, Result};
use tauri::State;

use crate::accounts::Accounts;
use crate::git::{
    advanced, branches, cmdlog, commit, files, history, ops, repo, runner, stash, status, sync,
};
use crate::hosting;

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
pub async fn repo_clone(
    state: State<'_, Accounts>,
    url: String,
    parent: PathBuf,
    options: Option<repo::CloneOptions>,
) -> Result<repo::RepoInfo> {
    crate::net::ensure_online()?;
    let envs = hosting::env_for_url(&state, &url);
    let options = options.unwrap_or_default();
    blocking(move || repo::clone_with(&url, &parent, &envs, &options)).await
}

#[tauri::command]
pub async fn repo_status(path: PathBuf) -> Result<status::Status> {
    blocking(move || status::status(&path)).await
}

#[tauri::command]
pub async fn repo_files(path: PathBuf, known: Option<String>) -> Result<files::FileList> {
    blocking(move || files::list(&path, known.as_deref())).await
}

#[tauri::command]
pub async fn repo_commit(
    path: PathBuf,
    plans: Vec<commit::CommitPlan>,
) -> Result<Vec<commit::CommitResult>> {
    blocking(move || commit::commit_many(&path, &plans)).await
}

#[tauri::command]
pub async fn repo_log(
    path: PathBuf,
    limit: Option<u32>,
    skip: Option<u32>,
) -> Result<Vec<history::Commit>> {
    blocking(move || history::log(&path, limit.unwrap_or(400), skip.unwrap_or(0))).await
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
pub async fn branch_create(
    path: PathBuf,
    name: String,
    checkout: bool,
    start: Option<String>,
) -> Result<()> {
    blocking(move || branches::create(&path, &name, checkout, start.as_deref())).await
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

#[tauri::command]
pub async fn repo_fetch(state: State<'_, Accounts>, path: PathBuf) -> Result<sync::SyncResult> {
    crate::net::ensure_online()?;
    let envs = hosting::git_env(&state, &path);
    blocking(move || sync::fetch(&path, &envs)).await
}

#[tauri::command]
pub async fn repo_pull(
    state: State<'_, Accounts>,
    path: PathBuf,
    mode: sync::PullMode,
) -> Result<sync::SyncResult> {
    crate::net::ensure_online()?;
    let envs = hosting::git_env(&state, &path);
    blocking(move || sync::pull(&path, mode, &envs)).await
}

#[tauri::command]
pub async fn repo_push(
    state: State<'_, Accounts>,
    path: PathBuf,
    force: bool,
    tags: bool,
) -> Result<sync::SyncResult> {
    crate::net::ensure_online()?;
    let envs = hosting::git_env(&state, &path);
    blocking(move || sync::push(&path, force, tags, &envs)).await
}

#[tauri::command]
pub async fn tag_push(
    state: State<'_, Accounts>,
    path: PathBuf,
    name: String,
) -> Result<sync::SyncResult> {
    crate::net::ensure_online()?;
    let envs = hosting::git_env(&state, &path);
    blocking(move || sync::push_tag(&path, &name, &envs)).await
}

#[tauri::command]
pub async fn files_stage(path: PathBuf, files: Vec<String>) -> Result<()> {
    blocking(move || ops::stage(&path, &files)).await
}

#[tauri::command]
pub async fn files_unstage(path: PathBuf, files: Vec<String>) -> Result<()> {
    blocking(move || ops::unstage(&path, &files)).await
}

#[tauri::command]
pub async fn files_discard(path: PathBuf, items: Vec<ops::DiscardItem>) -> Result<()> {
    blocking(move || ops::discard(&path, &items)).await
}

#[tauri::command]
pub async fn worktree_diff(
    path: PathBuf,
    file: String,
    untracked: bool,
    full: Option<bool>,
) -> Result<history::Diff> {
    blocking(move || ops::worktree_diff(&path, &file, untracked, full.unwrap_or(false))).await
}

#[tauri::command]
pub async fn commit_undo(path: PathBuf) -> Result<()> {
    blocking(move || ops::undo_last_commit(&path)).await
}

#[tauri::command]
pub async fn commit_amend(path: PathBuf, message: String) -> Result<()> {
    blocking(move || ops::amend_message(&path, &message)).await
}

#[tauri::command]
pub async fn commit_revert(path: PathBuf, oid: String) -> Result<()> {
    blocking(move || ops::revert(&path, &oid)).await
}

#[tauri::command]
pub async fn commit_cherry_pick(path: PathBuf, oid: String) -> Result<()> {
    blocking(move || ops::cherry_pick(&path, &oid)).await
}

#[tauri::command]
pub async fn repo_reset(path: PathBuf, oid: String, mode: ops::ResetMode) -> Result<()> {
    blocking(move || ops::reset(&path, &oid, mode)).await
}

#[tauri::command]
pub async fn operation_abort(path: PathBuf) -> Result<()> {
    blocking(move || ops::abort_operation(&path)).await
}

#[tauri::command]
pub async fn repo_tags(path: PathBuf) -> Result<Vec<ops::Tag>> {
    blocking(move || ops::tags(&path)).await
}

#[tauri::command]
pub async fn tag_create(
    path: PathBuf,
    name: String,
    oid: String,
    message: Option<String>,
) -> Result<()> {
    blocking(move || ops::tag_create(&path, &name, &oid, message.as_deref())).await
}

#[tauri::command]
pub async fn tag_delete(path: PathBuf, name: String) -> Result<()> {
    blocking(move || ops::tag_delete(&path, &name)).await
}

#[tauri::command]
pub async fn stash_push(path: PathBuf, message: Option<String>, untracked: bool) -> Result<()> {
    blocking(move || ops::stash_push(&path, message.as_deref(), untracked)).await
}

#[tauri::command]
pub async fn stash_action(path: PathBuf, name: String, action: ops::StashAction) -> Result<()> {
    blocking(move || ops::stash_action(&path, &name, action)).await
}

#[tauri::command]
pub async fn remote_add(path: PathBuf, name: String, url: String) -> Result<repo::RepoInfo> {
    blocking(move || {
        ops::remote_add(&path, &name, &url)?;
        repo::inspect(&path)
    })
    .await
}

#[tauri::command]
pub async fn file_diff(path: PathBuf, file: String, staged: bool) -> Result<String> {
    blocking(move || advanced::file_diff(&path, &file, staged)).await
}

#[tauri::command]
pub async fn patch_apply(path: PathBuf, patch: String, cached: bool, reverse: bool) -> Result<()> {
    blocking(move || advanced::apply_patch(&path, &patch, cached, reverse)).await
}

#[tauri::command]
pub async fn operation_state(path: PathBuf) -> Result<advanced::OperationState> {
    blocking(move || advanced::operation_state(&path)).await
}

#[tauri::command]
pub async fn operation_continue(path: PathBuf) -> Result<()> {
    blocking(move || advanced::continue_operation(&path)).await
}

#[tauri::command]
pub async fn conflict_read(path: PathBuf, file: String) -> Result<String> {
    blocking(move || advanced::read_file(&path, &file)).await
}

#[tauri::command]
pub async fn conflict_resolve(path: PathBuf, file: String, content: String) -> Result<()> {
    blocking(move || advanced::resolve_file(&path, &file, &content)).await
}

#[tauri::command]
pub async fn conflict_take(path: PathBuf, file: String, side: String) -> Result<()> {
    blocking(move || advanced::resolve_side(&path, &file, &side)).await
}

#[tauri::command]
pub async fn branch_merge(path: PathBuf, name: String, no_ff: bool) -> Result<()> {
    blocking(move || advanced::merge_branch(&path, &name, no_ff)).await
}

#[tauri::command]
pub async fn branch_rebase(path: PathBuf, name: String) -> Result<()> {
    blocking(move || advanced::rebase_onto(&path, &name)).await
}

#[tauri::command]
pub async fn rebase_commits(path: PathBuf, base: String) -> Result<Vec<advanced::RebaseCommit>> {
    blocking(move || advanced::rebase_commits(&path, &base)).await
}

#[tauri::command]
pub async fn rebase_run(
    path: PathBuf,
    base: String,
    steps: Vec<advanced::RebaseStep>,
) -> Result<()> {
    blocking(move || advanced::rebase_interactive(&path, &base, &steps)).await
}

#[tauri::command]
pub async fn repo_reflog(path: PathBuf) -> Result<Vec<advanced::ReflogEntry>> {
    blocking(move || advanced::reflog(&path, 200)).await
}

#[tauri::command]
pub async fn file_history(path: PathBuf, file: String) -> Result<Vec<advanced::FileCommit>> {
    blocking(move || advanced::file_history(&path, &file)).await
}

#[tauri::command]
pub async fn file_blame(path: PathBuf, file: String) -> Result<Vec<advanced::BlameLine>> {
    blocking(move || advanced::blame(&path, &file)).await
}

#[tauri::command]
pub async fn repo_worktrees(path: PathBuf) -> Result<Vec<advanced::Worktree>> {
    blocking(move || advanced::worktrees(&path)).await
}

#[tauri::command]
pub async fn worktree_add(path: PathBuf, dir: String, branch: String, create: bool) -> Result<()> {
    blocking(move || advanced::worktree_add(&path, &dir, &branch, create)).await
}

#[tauri::command]
pub async fn worktree_remove(path: PathBuf, dir: String, force: bool) -> Result<()> {
    blocking(move || advanced::worktree_remove(&path, &dir, force)).await
}

#[tauri::command]
pub async fn repo_submodules(path: PathBuf) -> Result<Vec<advanced::Submodule>> {
    blocking(move || advanced::submodules(&path)).await
}

#[tauri::command]
pub async fn submodules_update(state: State<'_, Accounts>, path: PathBuf) -> Result<String> {
    crate::net::ensure_online()?;
    let envs = hosting::git_env(&state, &path);
    blocking(move || advanced::submodules_update(&path, &envs)).await
}

#[tauri::command]
pub async fn lfs_info(path: PathBuf) -> Result<advanced::LfsInfo> {
    blocking(move || advanced::lfs_info(&path)).await
}

#[tauri::command]
pub async fn lfs_track(path: PathBuf, pattern: String, untrack: bool) -> Result<()> {
    blocking(move || advanced::lfs_track(&path, &pattern, untrack)).await
}

#[tauri::command]
pub async fn lfs_pull(state: State<'_, Accounts>, path: PathBuf) -> Result<String> {
    crate::net::ensure_online()?;
    let envs = hosting::git_env(&state, &path);
    blocking(move || advanced::lfs_pull(&path, &envs)).await
}

#[tauri::command]
pub async fn lfs_locks(
    state: State<'_, Accounts>,
    path: PathBuf,
) -> Result<Vec<advanced::LfsLock>> {
    crate::net::ensure_online()?;
    let envs = hosting::git_env(&state, &path);
    blocking(move || advanced::lfs_locks(&path, &envs)).await
}

#[tauri::command]
pub async fn lfs_lock(
    state: State<'_, Accounts>,
    path: PathBuf,
    file: String,
    unlock: bool,
    force: bool,
) -> Result<()> {
    crate::net::ensure_online()?;
    let envs = hosting::git_env(&state, &path);
    blocking(move || advanced::lfs_lock(&path, &file, unlock, force, &envs)).await
}

#[tauri::command]
pub async fn repo_people(path: PathBuf) -> Result<Vec<advanced::Person>> {
    blocking(move || advanced::people(&path)).await
}

#[tauri::command]
pub async fn commit_template(path: PathBuf) -> Result<Option<String>> {
    blocking(move || advanced::commit_template(&path)).await
}

#[tauri::command]
pub async fn signing_get(path: PathBuf) -> Result<advanced::Signing> {
    blocking(move || advanced::signing_get(&path)).await
}

#[tauri::command]
pub async fn signing_set(path: PathBuf, signing: advanced::Signing) -> Result<()> {
    blocking(move || advanced::signing_set(&path, &signing)).await
}

#[tauri::command]
pub async fn repo_hooks(path: PathBuf) -> Result<Vec<advanced::Hook>> {
    blocking(move || advanced::hooks(&path)).await
}

#[tauri::command]
pub async fn hook_toggle(path: PathBuf, name: String, enable: bool) -> Result<()> {
    blocking(move || advanced::hook_toggle(&path, &name, enable)).await
}

#[tauri::command]
pub async fn patch_create(path: PathBuf, oid: String, dest: PathBuf) -> Result<Vec<String>> {
    blocking(move || advanced::format_patch(&path, &oid, &dest)).await
}

#[tauri::command]
pub async fn patch_apply_file(path: PathBuf, file: PathBuf) -> Result<String> {
    blocking(move || advanced::apply_patch_file(&path, &file)).await
}

#[tauri::command]
pub async fn git_console(
    state: State<'_, Accounts>,
    path: PathBuf,
    line: String,
) -> Result<advanced::ConsoleResult> {
    let envs = hosting::git_env(&state, &path);
    blocking(move || advanced::console(&path, &line, &envs)).await
}

#[tauri::command]
pub async fn scale_info(path: PathBuf) -> Result<crate::git::scale::ScaleInfo> {
    blocking(move || crate::git::scale::info(&path)).await
}

#[tauri::command]
pub async fn scale_apply(
    path: PathBuf,
    settings: crate::git::scale::ScaleSettings,
) -> Result<crate::git::scale::ScaleInfo> {
    blocking(move || crate::git::scale::apply(&path, &settings)).await
}

#[tauri::command]
pub async fn sparse_set(
    path: PathBuf,
    folders: Vec<String>,
) -> Result<crate::git::scale::ScaleInfo> {
    blocking(move || crate::git::scale::sparse_set(&path, &folders)).await
}

#[tauri::command]
pub async fn repo_folders(path: PathBuf, parent: Option<String>) -> Result<Vec<String>> {
    blocking(move || crate::git::scale::folders(&path, parent.as_deref())).await
}

#[tauri::command]
pub async fn repo_unshallow(
    state: State<'_, Accounts>,
    path: PathBuf,
) -> Result<crate::git::scale::ScaleInfo> {
    crate::net::ensure_online()?;
    let envs = hosting::git_env(&state, &path);
    blocking(move || crate::git::scale::unshallow(&path, &envs)).await
}
