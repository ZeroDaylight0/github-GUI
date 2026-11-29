mod accounts;
mod ai;
mod commands;
mod error;
mod git;
mod hosting;
mod mingit;
mod net;
mod oauth;
mod system;
mod templates;
mod tool;
mod tray;
mod watcher;
mod workflows;

use tauri::Emitter;

pub use git::credentials::ARG as CREDENTIAL_HELPER_ARG;

/// Runs as git's credential helper (see `git::credentials`); returns the exit code.
pub fn credential_helper(action: Option<&str>) -> i32 {
    git::credentials::helper_main(action)
}

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct Progress {
    dir: String,
    text: String,
    percent: Option<u8>,
}

/// Forwards git's progress lines ("Receiving objects:  42% (…)") to the UI, at most ten
/// a second; the last line of a phase (100%) always goes through.
fn progress_sink(handle: tauri::AppHandle) -> impl Fn(&std::path::Path, &str) + Send + Sync {
    let last = std::sync::Mutex::new(std::time::Instant::now() - std::time::Duration::from_secs(1));
    move |dir, text| {
        let percent = text
            .split_once('%')
            .and_then(|(head, _)| head.rsplit(' ').next())
            .and_then(|n| n.trim().parse::<u8>().ok());
        let done = percent == Some(100);
        if let Ok(mut l) = last.lock() {
            if !done && l.elapsed() < std::time::Duration::from_millis(100) {
                return;
            }
            *l = std::time::Instant::now();
        }
        let _ = handle.emit(
            "git-progress",
            Progress {
                dir: dir.to_string_lossy().into_owned(),
                text: text.to_string(),
                percent,
            },
        );
    }
}

/// Pieces integration tests and the large-repository benchmark drive directly.
#[doc(hidden)]
pub mod testing {
    pub use crate::git::credentials::{GitEnv, set_helper_exe};
    pub use crate::git::{branches, files, history, repo, scale, status, sync};

    /// A hosting service driven without the app: the Gitea integration test.
    pub mod forge {
        pub use crate::accounts::{Account, Provider};
        pub use crate::hosting::gitea::Gitea;
        pub use crate::hosting::{
            Forge, MergeMethod, NewPull, NewRepo, ReviewEvent, Target, api_base, current_user,
        };
        pub use crate::net::{NetConfig, net_configure};
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tool::init_from_env();
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .on_window_event(|window, event| {
            // Started by `git difftool` or `git mergetool`: closing the window ends the run,
            // and a merge closed without saving is reported to git as unresolved.
            if tool::active() && matches!(event, tauri::WindowEvent::CloseRequested { .. }) {
                tool::tool_close(tauri::Manager::app_handle(window).clone());
            }
        })
        .setup(|app| {
            // A diff or merge window is short-lived: no tray icon, no file watching.
            if !tool::active() {
                tray::create(app.handle())?;
                watcher::init(app.handle());
            }
            accounts::init(app.handle());
            let handle = app.handle().clone();
            git::cmdlog::set_sink(Box::new(move |entry| {
                let _ = handle.emit("git-command", entry);
            }));
            let handle = app.handle().clone();
            git::runner::set_progress_sink(Box::new(progress_sink(handle)));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            tray::set_tray_labels,
            commands::git_info,
            mingit::mingit_install,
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
            hosting::jenkins::jenkins_config,
            hosting::jenkins::jenkins_configure,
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
            tool::tool_request,
            tool::tool_diff,
            tool::tool_merge_files,
            tool::tool_merge_save,
            tool::tool_close,
            tool::tool_setup,
            tool::tool_setup_status,
            ai::ai_presets,
            ai::ai_key_status,
            ai::ai_key_set,
            ai::ai_models,
            ai::ai_chat,
            ai::ai_cancel,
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
            commands::scale_info,
            commands::scale_apply,
            commands::sparse_set,
            commands::repo_folders,
            commands::repo_unshallow,
            watcher::watch_repo,
            watcher::unwatch_repo,
            workflows::safety_preview,
            workflows::safety_guard,
            workflows::safety_points,
            workflows::safety_save,
            workflows::safety_restore,
            workflows::safety_delete,
            workflows::doctor_run,
            workflows::doctor_fix,
            workflows::bisect_state,
            workflows::bisect_start,
            workflows::bisect_mark,
            workflows::bisect_reset,
            workflows::bisect_test,
            workflows::command_cancel,
            workflows::workspace_list,
            workflows::workspace_create,
            workflows::workspace_diff,
            workflows::workspace_take,
            workflows::workspace_remove,
            workflows::workspace_test,
            workflows::workspace_start,
            workflows::blob_pair,
            workflows::diff_ignoring_space,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Grafit");
}
