use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Mutex;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum OperationState {
    Idle,
    Scanning,
    ScanReady { scan_id: String },
    ScanStale,
    Previewing { scan_id: String },
    Running { scan_id: String },
    Paused { scan_id: String },
    Interrupted,
    Completed { run_id: String },
    Failed { run_id: Option<String> },
}

impl Default for OperationState {
    fn default() -> Self { OperationState::Idle }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanSummary {
    pub scan_id: String,
    pub eligible_count: usize,
    pub eligible_bytes: Option<u64>,
    pub skipped_repo_folders: usize,
    pub skipped_symlinks: usize,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunSummary {
    pub run_id: String,
    pub transferred: usize,
    pub skipped: usize,
    pub errors: usize,
    pub error_details: Vec<String>,
    pub interrupted: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersistedState {
    pub backup_root: Option<String>,
    pub drive_backup_root: Option<String>,
    pub client_id: Option<String>,
    #[serde(default)]
    pub client_secret: Option<String>,
    pub has_auth: bool,
    #[serde(default)]
    pub exclude_patterns: Vec<String>,
    #[serde(default = "default_honor_gitignore")]
    pub honor_gitignore: bool,
    pub last_run: Option<RunSummary>,
    pub last_error_log: Vec<String>,
}

fn default_honor_gitignore() -> bool { true }

impl Default for PersistedState {
    fn default() -> Self {
        Self {
            backup_root: None,
            drive_backup_root: None,
            client_id: None,
            client_secret: None,
            has_auth: false,
            exclude_patterns: Vec::new(),
            honor_gitignore: true,
            last_run: None,
            last_error_log: Vec::new(),
        }
    }
}
#[derive(Debug)]
pub struct FrozenScan {
    pub scan_id: String,
    pub backup_root: PathBuf,
    pub summary: ScanSummary,
    pub files_from_path: Option<PathBuf>,
}

pub struct AppState {
    pub inner: Mutex<AppStateInner>,
    pub app_data_dir: PathBuf,
    pub temp_dir: PathBuf,
}

#[derive(Default)]
pub struct AppStateInner {
    pub backup_root: Option<PathBuf>,
    pub drive_backup_root: String,
    pub client_id: Option<String>,
    pub client_secret: Option<String>,
    pub exclude_patterns: Vec<String>,
    pub honor_gitignore: bool,
    pub operation_state: OperationState,
    pub scan: Option<FrozenScan>,
    pub last_run: Option<RunSummary>,
    pub last_error_log: Vec<String>,
    pub rclone_path: Option<PathBuf>,
    // handle to running child process
    pub child: Option<tokio::process::Child>,
    pub paused: bool,
}

impl AppState {
    pub fn new(app_data_dir: PathBuf, temp_dir: PathBuf) -> Self {
        let drive_default = format!("Backups/{}", hostname());
        let mut inner = AppStateInner::default();
        inner.drive_backup_root = drive_default;
        inner.exclude_patterns = crate::scanner::DEFAULT_EXCLUDES.iter().map(|s| s.to_string()).collect();
        inner.honor_gitignore = true;
        Self {
            inner: Mutex::new(inner),
            app_data_dir,
            temp_dir,
        }
    }
}

fn hostname() -> String {
    std::env::var("HOSTNAME")
        .or_else(|_| std::env::var("COMPUTERNAME"))
        .unwrap_or_else(|_| "machine".to_string())
}