mod commands;
mod error;
mod git;
mod tray;
mod watcher;

use tauri::Emitter;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            tray::create(app.handle())?;
            watcher::init(app.handle());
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
            watcher::watch_repo,
            watcher::unwatch_repo,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Grafit");
}
