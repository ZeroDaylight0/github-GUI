mod accounts;
mod commands;
mod error;
mod git;
mod hosting;
mod net;
mod oauth;
mod system;
mod templates;
mod tray;
mod watcher;

use tauri::Emitter;

pub use git::credentials::ARG as CREDENTIAL_HELPER_ARG;

/// Runs as git's credential helper (see `git::credentials`); returns the exit code.
pub fn credential_helper(action: Option<&str>) -> i32 {
    git::credentials::helper_main(action)
}

/// Pieces integration tests drive directly.
#[doc(hidden)]
pub mod testing {
    pub use crate::git::credentials::{GitEnv, set_helper_exe};
    pub use crate::git::sync;
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            tray::create(app.handle())?;
            watcher::init(app.handle());
            accounts::init(app.handle());
            let handle = app.handle().clone();
            git::cmdlog::set_sink(Box::new(move |entry| {
                let _ = handle.emit("git-command", entry);
            }));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            tray::set_tray_labels,
            commands::git_info,
            commands::repo_open,
            commands::repo_init,
            commands::repo_clone,
            commands::repo_status,
            commands::repo_commit,
            commands::repo_files,
            commands::repo_log,
            commands::commit_files,
            commands::commit_diff,
            commands::repo_branches,
            commands::repo_stashes,
            commands::branch_checkout,
            commands::branch_create,
            commands::branch_delete,
            commands::git_command_log,
            commands::repo_fetch,
            commands::repo_pull,
            commands::repo_push,
            commands::tag_push,
            commands::files_stage,
            commands::files_unstage,
            commands::files_discard,
            commands::worktree_diff,
            commands::commit_undo,
            commands::commit_amend,
            commands::commit_revert,
            commands::commit_cherry_pick,
            commands::repo_reset,
            commands::operation_abort,
            commands::repo_tags,
            commands::tag_create,
            commands::tag_delete,
            commands::stash_push,
            commands::stash_action,
            commands::remote_add,
            hosting::hosting_repo,
            hosting::hosting_pulls,
            hosting::hosting_issues,
            hosting::hosting_runs,
            hosting::hosting_run_jobs,
            hosting::hosting_job_log,
            hosting::hosting_releases,
            hosting::hosting_create_pull,
            hosting::hosting_user_repos,
            hosting::hosting_publish,
            templates::repo_starter_files,
            commands::lfs_locks,
            commands::lfs_lock,
            commands::repo_people,
            commands::commit_template,
            commands::file_diff,
            commands::patch_apply,
            commands::operation_state,
            commands::operation_continue,
            commands::conflict_read,
            commands::conflict_resolve,
            commands::conflict_take,
            commands::branch_merge,
            commands::branch_rebase,
            commands::rebase_commits,
            commands::rebase_run,
            commands::repo_reflog,
            commands::file_history,
            commands::file_blame,
            commands::repo_worktrees,
            commands::worktree_add,
            commands::worktree_remove,
            commands::repo_submodules,
            commands::submodules_update,
            commands::lfs_info,
            commands::lfs_track,
            commands::lfs_pull,
            commands::signing_get,
            commands::signing_set,
            commands::repo_hooks,
            commands::hook_toggle,
            commands::patch_create,
            commands::patch_apply_file,
            commands::git_console,
            hosting::hosting_pull_detail,
            hosting::hosting_review,
            hosting::hosting_merge,
            hosting::hosting_line_comment,
            hosting::hosting_add_ssh_key,
            system::admin_policy,
            system::save_text,
            system::reveal_folder,
            system::open_in_editor,
            system::installed_editors,
            system::open_terminal,
            system::ssh_keys,
            system::ssh_generate,
            net::net_configure,
            accounts::accounts_list,
            accounts::account_add,
            accounts::account_remove,
            accounts::account_set_default,
            accounts::github_client_id,
            accounts::github_device_start,
            accounts::github_device_poll,
            oauth::github_web_available,
            oauth::github_web_signin,
            oauth::github_web_cancel,
            watcher::watch_repo,
            watcher::unwatch_repo,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Grafit");
}
