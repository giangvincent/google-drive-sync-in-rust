use crate::config;
use crate::rclone;
use crate::scanner;
use crate::state::{AppState, FrozenScan, OperationState, RunSummary, ScanSummary};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, State};

#[derive(Serialize, Deserialize, Clone)]
pub struct PrereqStatus {
    pub available: bool,
    pub version: Option<String>,
    pub guidance: Option<String>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct AppStatus {
    pub operation_state: OperationState,
    pub backup_root: Option<String>,
    pub drive_backup_root: String,
    pub scan: Option<ScanSummary>,
    pub last_run: Option<RunSummary>,
    pub auth_ready: bool,
    pub has_credentials: bool,
    pub exclude_patterns: Vec<String>,
    pub honor_gitignore: bool,
    pub rclone_available: bool,
}

#[tauri::command]
pub fn check_prereqs(state: State<AppState>) -> PrereqStatus {
    let mut st = state.inner.lock().unwrap();
    if let Some(p) = rclone::find_rclone() {
        let ver = rclone::version(&p).ok();
        st.rclone_path = Some(p);
        PrereqStatus { available: true, version: ver, guidance: None }
    } else {
        st.rclone_path = None;
        PrereqStatus { available: false, version: None, guidance: Some(rclone::os_install_guidance()) }
    }
}

#[tauri::command]
pub fn get_status(state: State<AppState>) -> AppStatus {
    let st = state.inner.lock().unwrap();
    let has_creds = st.client_id.is_some() && st.client_secret.is_some();
    let auth_ready = has_creds && config::has_auth_token(&state.app_data_dir);
    AppStatus {
        operation_state: st.operation_state.clone(),
        backup_root: st.backup_root.as_ref().map(|p| p.to_string_lossy().to_string()),
        drive_backup_root: st.drive_backup_root.clone(),
        scan: st.scan.as_ref().map(|s| s.summary.clone()),
        last_run: st.last_run.clone(),
        auth_ready,
        has_credentials: has_creds,
        exclude_patterns: st.exclude_patterns.clone(),
        honor_gitignore: st.honor_gitignore,
        rclone_available: st.rclone_path.is_some() || rclone::find_rclone().is_some(),
    }
}

#[tauri::command]
pub fn set_backup_root(state: State<AppState>, path: String) -> Result<String, String> {
    let real = scanner::validate_backup_root(std::path::Path::new(&path))?;
    let mut st = state.inner.lock().unwrap();
    st.backup_root = Some(real.clone());
    // invalidate scan
    st.scan = None;
    st.operation_state = OperationState::ScanStale;
    // persist
    let ps = crate::state::PersistedState {
        backup_root: Some(real.to_string_lossy().to_string()),
        drive_backup_root: Some(st.drive_backup_root.clone()),
        client_id: st.client_id.clone(),
        client_secret: st.client_secret.clone(),
        has_auth: config::has_auth_token(&state.app_data_dir),
        exclude_patterns: st.exclude_patterns.clone(),
        honor_gitignore: st.honor_gitignore,
        last_run: st.last_run.clone(),
        last_error_log: st.last_error_log.clone(),
    };
    config::save_state(&state.app_data_dir, &ps);
    Ok(real.to_string_lossy().to_string())
}

#[tauri::command]
pub fn set_drive_backup_root(state: State<AppState>, path: String) -> Result<(), String> {
    let mut st = state.inner.lock().unwrap();
    st.drive_backup_root = path;
    st.scan = None;
    st.operation_state = OperationState::ScanStale;
    let ps = crate::state::PersistedState {
        backup_root: st.backup_root.as_ref().map(|p| p.to_string_lossy().to_string()),
        drive_backup_root: Some(st.drive_backup_root.clone()),
        client_id: st.client_id.clone(),
        client_secret: st.client_secret.clone(),
        has_auth: config::has_auth_token(&state.app_data_dir),
        exclude_patterns: st.exclude_patterns.clone(),
        honor_gitignore: st.honor_gitignore,
        last_run: st.last_run.clone(),
        last_error_log: st.last_error_log.clone(),
    };
    config::save_state(&state.app_data_dir, &ps);
    Ok(())
}

#[tauri::command]
pub fn set_exclude_patterns(state: State<AppState>, patterns: Vec<String>) -> Result<(), String> {
    let mut st = state.inner.lock().unwrap();
    st.exclude_patterns = patterns;
    st.scan = None;
    st.operation_state = OperationState::ScanStale;
    let ps = crate::state::PersistedState {
        backup_root: st.backup_root.as_ref().map(|p| p.to_string_lossy().to_string()),
        drive_backup_root: Some(st.drive_backup_root.clone()),
        client_id: st.client_id.clone(),
        client_secret: st.client_secret.clone(),
        exclude_patterns: st.exclude_patterns.clone(),
        honor_gitignore: st.honor_gitignore,
        has_auth: config::has_auth_token(&state.app_data_dir),
        last_run: st.last_run.clone(),
        last_error_log: st.last_error_log.clone(),
    };
    config::save_state(&state.app_data_dir, &ps);
    Ok(())
}

#[tauri::command]
pub fn set_honor_gitignore(state: State<AppState>, honor: bool) -> Result<(), String> {
    let mut st = state.inner.lock().unwrap();
    st.honor_gitignore = honor;
    st.scan = None;
    st.operation_state = OperationState::ScanStale;
    let ps = crate::state::PersistedState {
        backup_root: st.backup_root.as_ref().map(|p| p.to_string_lossy().to_string()),
        drive_backup_root: Some(st.drive_backup_root.clone()),
        client_id: st.client_id.clone(),
        client_secret: st.client_secret.clone(),
        exclude_patterns: st.exclude_patterns.clone(),
        honor_gitignore: st.honor_gitignore,
        has_auth: config::has_auth_token(&state.app_data_dir),
        last_run: st.last_run.clone(),
        last_error_log: st.last_error_log.clone(),
    };
    config::save_state(&state.app_data_dir, &ps);
    Ok(())
}

#[tauri::command]
pub fn scan_backup_root(state: State<AppState>) -> Result<ScanSummary, String> {
    let root = {
        let st = state.inner.lock().unwrap();
        st.backup_root.clone().ok_or("No backup root set")?
    };
    // validate again
    let real = scanner::validate_backup_root(&root)?;
    let excludes = state.inner.lock().unwrap().exclude_patterns.clone();
    let honor = state.inner.lock().unwrap().honor_gitignore;
    let (files, mut summary, _warnings) = scanner::scan(&real, &excludes, honor)?;
    let scan_id = uuid::Uuid::new_v4().to_string();
    summary.scan_id = scan_id.clone();
    // write files-from temp file
    let temp_path = state.temp_dir.join(format!("files-from-{}.txt", scan_id));
    let _ = std::fs::create_dir_all(&state.temp_dir);
    let content = files.join("\n");
    std::fs::write(&temp_path, content).map_err(|e| e.to_string())?;
    let frozen = FrozenScan {
        scan_id: scan_id.clone(),
        backup_root: real.clone(),
        summary: summary.clone(),
        files_from_path: Some(temp_path),
    };
    let mut st = state.inner.lock().unwrap();
    st.backup_root = Some(real);
    st.scan = Some(frozen);
    st.operation_state = OperationState::ScanReady { scan_id };
    // persist summary metadata (not full list)
    let ps = crate::state::PersistedState {
        backup_root: st.backup_root.as_ref().map(|p| p.to_string_lossy().to_string()),
        drive_backup_root: Some(st.drive_backup_root.clone()),
        client_id: st.client_id.clone(),
        client_secret: st.client_secret.clone(),
        has_auth: config::has_auth_token(&state.app_data_dir),
        exclude_patterns: st.exclude_patterns.clone(),
        honor_gitignore: st.honor_gitignore,
        last_run: st.last_run.clone(),
        last_error_log: st.last_error_log.clone(),
    };
    config::save_state(&state.app_data_dir, &ps);
    Ok(summary)
}

#[tauri::command]
pub fn save_auth_config(state: State<AppState>, client_id: String, client_secret: String) -> Result<(), String> {
    let mut st = state.inner.lock().unwrap();
    st.client_id = Some(client_id);
    st.client_secret = Some(client_secret);
    // invalidate scan
    st.scan = None;
    st.operation_state = OperationState::ScanStale;
    let ps = crate::state::PersistedState {
        backup_root: st.backup_root.as_ref().map(|p| p.to_string_lossy().to_string()),
        drive_backup_root: Some(st.drive_backup_root.clone()),
        client_id: st.client_id.clone(),
        client_secret: st.client_secret.clone(),
        has_auth: config::has_auth_token(&state.app_data_dir),
        exclude_patterns: st.exclude_patterns.clone(),
        honor_gitignore: st.honor_gitignore,
        last_run: st.last_run.clone(),
        last_error_log: st.last_error_log.clone(),
    };
    config::save_state(&state.app_data_dir, &ps);
    Ok(())
}

#[tauri::command]
pub async fn authenticate(state: State<'_, AppState>, app: AppHandle) -> Result<String, String> {
    let (client_id, client_secret, config_path) = {
        let st = state.inner.lock().unwrap();
        let cid = st.client_id.clone().ok_or("Missing client_id")?;
        let csec = st.client_secret.clone().ok_or("Missing client_secret")?;
        let cp = config::rclone_config_path(&state.app_data_dir);
        (cid, csec, cp)
    };
    let _ = std::fs::create_dir_all(&state.app_data_dir);
    let rclone = state.inner.lock().unwrap().rclone_path.clone()
        .or_else(rclone::find_rclone).ok_or("rclone not found")?;
    // kill stale auth webserver on port 53682
    let _ = std::process::Command::new("pkill").args(["-f", "rclone"]).output();
    tokio::time::sleep(std::time::Duration::from_millis(500)).await;
    // remove any existing remote first (ignore errors)
    let _ = tokio::process::Command::new(&rclone)
        .args(["config", "delete", "gdrive_backup"])
        .arg("--config").arg(&config_path)
        .output().await;
    // create remote (triggers browser auth); timeout so we don't hang forever
    let create_future = tokio::process::Command::new(&rclone)
        .args(["config", "create", "gdrive_backup", "drive",
               &format!("client_id={}", client_id),
               &format!("client_secret={}", client_secret),
               "scope=drive.file"])
        .arg("--config").arg(&config_path)
        .output();
    let create_out = match tokio::time::timeout(std::time::Duration::from_secs(300), create_future).await {
        Ok(Ok(out)) => out,
        Ok(Err(e)) => return Err(e.to_string()),
        Err(_) => {
            let _ = std::process::Command::new("pkill").args(["-f", "rclone"]).output();
            return Err("Authentication timed out. Make sure your Google Cloud OAuth client has the redirect URI http://127.0.0.1:53682/ authorized, then retry.".to_string());
        }
    };
    if !create_out.status.success() {
        let stderr = String::from_utf8_lossy(&create_out.stderr).to_string();
        return Err(if stderr.trim().is_empty() {
            "rclone config create failed".to_string()
        } else {
            stderr
        });
    }
    // verify a token was actually stored; otherwise OAuth didn't complete
    if !config::has_auth_token(&state.app_data_dir) {
        return Err("OAuth did not complete (no token saved). Ensure your Google Cloud OAuth client has the authorized redirect URI http://127.0.0.1:53682/ and that you completed the browser sign-in, then retry.".to_string());
    }
    // mark auth ready
    let mut st = state.inner.lock().unwrap();
    st.operation_state = OperationState::Idle;
    let ps = crate::state::PersistedState {
        backup_root: st.backup_root.as_ref().map(|p| p.to_string_lossy().to_string()),
        drive_backup_root: Some(st.drive_backup_root.clone()),
        client_id: st.client_id.clone(),
        client_secret: st.client_secret.clone(),
        has_auth: true,
        exclude_patterns: st.exclude_patterns.clone(),
        honor_gitignore: st.honor_gitignore,
        last_run: st.last_run.clone(),
        last_error_log: st.last_error_log.clone(),
    };
    config::save_state(&state.app_data_dir, &ps);
    let _ = app;
    Ok("authenticated".to_string())
}

#[tauri::command]
pub fn sign_out(state: State<AppState>) -> Result<(), String> {
    let mut st = state.inner.lock().unwrap();
    st.client_id = None;
    st.client_secret = None;
    st.scan = None;
    st.operation_state = OperationState::ScanStale;
    let cp = config::rclone_config_path(&state.app_data_dir);
    let _ = std::fs::remove_file(&cp);
    let ps = crate::state::PersistedState {
        backup_root: st.backup_root.as_ref().map(|p| p.to_string_lossy().to_string()),
        drive_backup_root: Some(st.drive_backup_root.clone()),
        client_id: None,
        client_secret: None,
        has_auth: false,
        exclude_patterns: st.exclude_patterns.clone(),
        honor_gitignore: st.honor_gitignore,
        last_run: st.last_run.clone(),
        last_error_log: st.last_error_log.clone(),
    };
    config::save_state(&state.app_data_dir, &ps);
    Ok(())
}

#[tauri::command]
pub async fn preview_sync(state: State<'_, AppState>, app: AppHandle) -> Result<RunSummary, String> {
    do_run(app, state, true).await
}

#[tauri::command]
pub async fn start_sync(state: State<'_, AppState>, app: AppHandle) -> Result<RunSummary, String> {
    do_run(app, state, false).await
}

async fn do_run(app: AppHandle, state: State<'_, AppState>, dry_run: bool) -> Result<RunSummary, String> {
    let (backup_root, remote_dest, config_path, files_from, rclone, scan_id, eligible_count) = {
        let st = state.inner.lock().unwrap();
        let scan = st.scan.as_ref().ok_or("No valid scan")?;
        let br = scan.backup_root.clone();
        let ff = scan.files_from_path.clone().ok_or("No files-from")?;
        let rd = st.drive_backup_root.clone();
        let cp = config::rclone_config_path(&state.app_data_dir);
        let rc = st.rclone_path.clone().or_else(rclone::find_rclone).ok_or("rclone not found")?;
        let sid = scan.scan_id.clone();
        let ec = scan.summary.eligible_count;
        (br, rd, cp, ff, rc, sid, ec)
    };
    let args = rclone::copy_args(&backup_root, &remote_dest, &config_path, &files_from, dry_run);
    {
        let mut st = state.inner.lock().unwrap();
        if dry_run {
            st.operation_state = OperationState::Previewing { scan_id: scan_id.clone() };
        } else {
            st.operation_state = OperationState::Running { scan_id: scan_id.clone() };
        }
        st.paused = false;
    }
    let mut child = rclone::spawn_command(&rclone, &args)?;
    // store child handle
    // take stdout/stderr
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();
    {
        let mut st = state.inner.lock().unwrap();
        st.child = Some(child);
    }
    let app_clone = app.clone();
    let mut errors: Vec<String> = Vec::new();
    let mut transferred_files: usize = 0;
    // drain stdout concurrently
    if let Some(out) = stdout {
        let appc = app_clone.clone();
        tokio::spawn(async move {
            use tokio::io::{AsyncBufReadExt, BufReader};
            let mut reader = BufReader::new(out).lines();
            while let Ok(Some(line)) = reader.next_line().await {
                let _ = appc.emit("rclone-progress", line);
            }
        });
    }
    // read stderr (progress) in this task
    if let Some(err) = stderr {
        use tokio::io::{AsyncBufReadExt, BufReader};
        let mut reader = BufReader::new(err).lines();
        while let Ok(Some(line)) = reader.next_line().await {
            let _ = app_clone.emit("rclone-progress", line.clone());
            let trimmed = line.trim();
            if !trimmed.is_empty() {
                // errors are ERROR-level lines; retry notices are not separate failures
                let is_error = line.contains("ERROR :") || line.contains("ERROR:");
                let is_retry = line.contains("Attempt ") && line.contains("failed with");
                if is_error && !is_retry {
                    errors.push(line.clone());
                }
            }
            // track completed file count from "Transferred: N / M" (file-count lines only)
            if let Some(pos) = line.find("Transferred:") {
                let rest = line[pos + "Transferred:".len()..].trim_start();
                if let Some(slash) = rest.find('/') {
                    let left = rest[..slash].trim();
                    let right = rest[slash + 1..].trim_start();
                    let right_digits: String = right.chars().take_while(|c| c.is_ascii_digit()).collect();
                    if !left.is_empty() && left.chars().all(|c| c.is_ascii_digit()) && !right_digits.is_empty() {
                        if let Ok(n) = left.parse::<usize>() {
                            transferred_files = n;
                        }
                    }
                }
            }
        }
    }
    // wait for child exit
    let mut child_opt = {
        let mut st = state.inner.lock().unwrap();
        st.child.take()
    };
    let status = if let Some(c) = child_opt.as_mut() {
        c.wait().await
    } else {
        return Err("child missing".to_string());
    };
    let success = status.map(|s| s.success()).unwrap_or(false);
    // cleanup child
    {
        let mut st = state.inner.lock().unwrap();
        st.child = None;
    }
    let run_id = uuid::Uuid::new_v4().to_string();
    let skipped = eligible_count.saturating_sub(transferred_files).saturating_sub(errors.len());
    let summary = RunSummary {
        run_id: run_id.clone(),
        transferred: transferred_files,
        skipped,
        errors: errors.len(),
        error_details: errors.clone(),
        interrupted: false,
    };
    // persist
    {
        let mut st = state.inner.lock().unwrap();
        st.last_run = Some(summary.clone());
        st.last_error_log = errors.clone();
        if success {
            st.operation_state = OperationState::Completed { run_id: run_id.clone() };
        } else {
            st.operation_state = OperationState::Failed { run_id: Some(run_id.clone()) };
        }
    }
    let st = state.inner.lock().unwrap();
    let ps = crate::state::PersistedState {
        backup_root: st.backup_root.as_ref().map(|p| p.to_string_lossy().to_string()),
        drive_backup_root: Some(st.drive_backup_root.clone()),
        client_id: st.client_id.clone(),
        client_secret: st.client_secret.clone(),
        has_auth: config::has_auth_token(&state.app_data_dir),
        exclude_patterns: st.exclude_patterns.clone(),
        honor_gitignore: st.honor_gitignore,
        last_run: st.last_run.clone(),
        last_error_log: st.last_error_log.clone(),
    };
    config::save_state(&state.app_data_dir, &ps);
    // write error log file
    let _ = std::fs::write(config::error_log_path(&state.app_data_dir), errors.join("\n"));
    // cleanup files-from? keep for resume; cleanup on new scan. For now keep.
    if !success {
        return Err("rclone failed".to_string());
    }
    Ok(summary)
}

#[tauri::command]
pub fn pause_sync(state: State<AppState>) -> Result<(), String> {
    let mut st = state.inner.lock().unwrap();
    if let Some(child) = st.child.as_mut() {
        let _ = child.start_kill();
    }
    st.child = None;
    st.paused = true;
    let scan_id = st.scan.as_ref().map(|s| s.scan_id.clone()).unwrap_or_default();
    st.operation_state = OperationState::Paused { scan_id };
    Ok(())
}

#[tauri::command]
pub async fn resume_sync(state: State<'_, AppState>, app: AppHandle) -> Result<RunSummary, String> {
    // rerun same operation (sync mode). We treat resume as start_sync again.
    do_run(app, state, false).await
}

#[tauri::command]
pub fn get_last_run(state: State<AppState>) -> Option<RunSummary> {
    state.inner.lock().unwrap().last_run.clone()
}

// cleanup temp files-from on app exit? handled in lib.