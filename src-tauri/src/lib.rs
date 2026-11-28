mod commands;
mod error;
mod git;
mod tray;
mod watcher;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            tray::create(app.handle())?;
            watcher::init(app.handle());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            tray::set_tray_labels,
            commands::git_info,
            commands::repo_open,
            commands::repo_init,
            commands::repo_status,
            commands::repo_commit,
            commands::repo_files,
            watcher::watch_repo,
            watcher::unwatch_repo,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Grafit");
}
