use crate::state::PersistedState;
use std::path::{Path, PathBuf};

pub fn app_data_dir() -> PathBuf {
    // tauri app data dir handled by caller; fallback
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("com.giangvincent.googledrivesync")
}

pub fn rclone_config_path(app_data: &Path) -> PathBuf {
    app_data.join("rclone.conf")
}

pub fn state_path(app_data: &Path) -> PathBuf {
    app_data.join("state.json")
}

pub fn error_log_path(app_data: &Path) -> PathBuf {
    app_data.join("last-run-errors.log")
}

pub fn temp_dir() -> PathBuf {
    std::env::temp_dir().join("google-drive-sync")
}

pub fn load_state(app_data: &Path) -> PersistedState {
    let p = state_path(app_data);
    if let Ok(b) = std::fs::read_to_string(&p) {
        serde_json::from_str(&b).unwrap_or_default()
    } else {
        PersistedState::default()
    }
}

pub fn save_state(app_data: &Path, s: &PersistedState) {
    let _ = std::fs::create_dir_all(app_data);
    let p = state_path(app_data);
    if let Ok(b) = serde_json::to_string_pretty(s) {
        let _ = std::fs::write(&p, b);
    }
}

pub fn ensure_dirs(app_data: &Path, temp: &Path) {
    let _ = std::fs::create_dir_all(app_data);
    let _ = std::fs::create_dir_all(temp);
}

pub fn has_auth_token(app_data: &Path) -> bool {
    let p = rclone_config_path(app_data);
    let Ok(content) = std::fs::read_to_string(&p) else { return false; };
    let mut in_section = false;
    for line in content.lines() {
        let t = line.trim();
        if t.starts_with('[') && t.ends_with(']') {
            in_section = t == "[gdrive_backup]";
            continue;
        }
        if in_section {
            if let Some((k, v)) = t.split_once('=') {
                if k.trim() == "token" && !v.trim().is_empty() {
                    return true;
                }
            }
        }
    }
    false
}
