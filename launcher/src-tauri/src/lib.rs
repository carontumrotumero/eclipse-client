mod backend_client;
mod commands;
mod installer;
pub mod mojang;
mod prepare;
mod java;
pub mod models;
mod seed;
mod settings;
mod storage;

use std::sync::Mutex;

use tauri::Manager;

use commands::AppState;
use storage::AppDirs;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_process::init())
        .setup(|app| {
            let dirs = AppDirs::resolve(&app.handle())?;
            app.manage(AppState { dirs: Mutex::new(dirs) });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_app_dirs,
            commands::list_instances,
            commands::detect_java,
            commands::start_install,
            commands::start_repair,
            commands::launch_instance,
            commands::clear_cache,
            commands::open_logs_dir,
            commands::prepare_launch,
            commands::get_settings,
            commands::update_settings,
            commands::sync_instances,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
