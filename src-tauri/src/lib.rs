mod commands;
mod config;
mod rclone;
mod scanner;
mod state;

use state::AppState;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let app_data = config::app_data_dir();
            let temp = config::temp_dir();
            config::ensure_dirs(&app_data, &temp);
            let persisted = config::load_state(&app_data);
            let st = AppState::new(app_data.clone(), temp);
            {
                let mut inner = st.inner.lock().unwrap();
                if let Some(br) = persisted.backup_root {
                    inner.backup_root = Some(std::path::PathBuf::from(br));
                }
                if let Some(dr) = persisted.drive_backup_root {
                    inner.drive_backup_root = dr;
                }
                inner.client_id = persisted.client_id;
                inner.client_secret = persisted.client_secret;
                if !persisted.exclude_patterns.is_empty() {
                    inner.exclude_patterns = persisted.exclude_patterns;
                }
                inner.honor_gitignore = persisted.honor_gitignore;
                inner.last_run = persisted.last_run;
                inner.last_error_log = persisted.last_error_log;
                inner.scan = None;
                inner.operation_state = state::OperationState::Idle;
            }
            app.manage(st);
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { .. } = event {
                let state = window.state::<AppState>();
                let mut inner = state.inner.lock().unwrap();
                if inner.child.is_some() {
                    if let Some(child) = inner.child.as_mut() {
                        let _ = child.start_kill();
                    }
                    inner.child = None;
                    inner.operation_state = state::OperationState::Interrupted;
                    let ps = state::PersistedState {
                        backup_root: inner.backup_root.as_ref().map(|p| p.to_string_lossy().to_string()),
                        drive_backup_root: Some(inner.drive_backup_root.clone()),
                        client_id: inner.client_id.clone(),
                        client_secret: inner.client_secret.clone(),
                        exclude_patterns: inner.exclude_patterns.clone(),
                        honor_gitignore: inner.honor_gitignore,
                        has_auth: inner.client_id.is_some() && config::has_auth_token(&state.app_data_dir),
                        last_run: inner.last_run.clone(),
                        last_error_log: inner.last_error_log.clone(),
                    };
                    config::save_state(&state.app_data_dir, &ps);
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::check_prereqs,
            commands::get_status,
            commands::set_backup_root,
            commands::set_drive_backup_root,
            commands::scan_backup_root,
            commands::save_auth_config,
            commands::set_exclude_patterns,
            commands::set_honor_gitignore,
            commands::authenticate,
            commands::sign_out,
            commands::preview_sync,
            commands::start_sync,
            commands::pause_sync,
            commands::resume_sync,
            commands::get_last_run,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}