use std::path::{Path, PathBuf};
use std::process::Stdio;

pub fn find_rclone() -> Option<PathBuf> {
    // search PATH
    if let Some(p) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&p) {
            let cand = dir.join("rclone");
            if cand.is_file() {
                return Some(cand);
            }
            #[cfg(target_os = "windows")]
            {
                let cand = dir.join("rclone.exe");
                if cand.is_file() { return Some(cand); }
            }
        }
    }
    None
}

pub fn version(path: &Path) -> Result<String, String> {
    let out = std::process::Command::new(path)
        .arg("version")
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).to_string());
    }
    let s = String::from_utf8_lossy(&out.stdout);
    Ok(s.lines().next().unwrap_or("").to_string())
}

pub fn os_install_guidance() -> String {
    #[cfg(target_os = "macos")]
    { "Install rclone via Homebrew: `brew install rclone`. Or download from https://rclone.org/install/".to_string() }
    #[cfg(target_os = "windows")]
    { "Install rclone via winget: `winget install Rclone.Rclone`, or download from https://rclone.org/install/".to_string() }
    #[cfg(target_os = "linux")]
    { "Install rclone via your package manager or `curl https://rclone.org/install.sh | sudo bash`.".to_string() }
    #[cfg(not(any(target_os="macos",target_os="windows",target_os="linux")))]
    { "Install rclone from https://rclone.org/install/".to_string() }
}

pub fn copy_args(
    backup_root: &Path,
    remote_dest: &str,
    config_path: &Path,
    files_from: &Path,
    dry_run: bool,
) -> Vec<String> {
    let mut args = vec![
        "copy".to_string(),
        backup_root.to_string_lossy().to_string(),
        format!("gdrive_backup:{}", remote_dest),
        "--config".to_string(),
        config_path.to_string_lossy().to_string(),
        "--files-from".to_string(),
        files_from.to_string_lossy().to_string(),
    ];
    // stats flags: emit at NOTICE so stats are not filtered out by the default
    // NOTICE log level (see research/rclone-progress-output.md); drop
    // --stats-one-line so the final block carries transferred/skipped counts.
    args.push("--stats".to_string());
    args.push("1s".to_string());
    args.push("--stats-log-level".to_string());
    args.push("NOTICE".to_string());
    if dry_run {
        args.push("--dry-run".to_string());
    }
    args
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn copy_args_include_dry_run_and_no_sync() {
        let args = copy_args(std::path::Path::new("/tmp/root"), "Backups/m", std::path::Path::new("/tmp/c.conf"), std::path::Path::new("/tmp/f.txt"), true);
        let joined = args.join(" ");
        assert!(joined.contains("copy"));
        assert!(joined.contains("--dry-run"));
        assert!(joined.contains("--files-from"));
        assert!(!joined.contains("sync"));
        assert!(!joined.contains("--update"));
    }
}

pub fn spawn_command(path: &Path, args: &[String]) -> Result<tokio::process::Child, String> {
    tokio::process::Command::new(path)
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())
}