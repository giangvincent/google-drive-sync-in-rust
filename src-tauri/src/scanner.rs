use crate::state::ScanSummary;
use std::fs;
use std::path::{Path, PathBuf};

pub fn resolve_root(input: &Path) -> Result<PathBuf, String> {
    if !input.exists() {
        return Err("Backup Root does not exist".to_string());
    }
    let real = fs::canonicalize(input).map_err(|e| format!("Cannot resolve Backup Root: {}", e))?;
    if !real.is_dir() {
        return Err("Backup Root is not a directory".to_string());
    }
    // readability check
    fs::read_dir(&real).map_err(|e| format!("Backup Root is not readable: {}", e))?;
    Ok(real)
}

pub fn is_git_repo_root(path: &Path) -> bool {
    path.join(".git").exists()
}

pub fn inside_ancestor_git_repo(path: &Path) -> bool {
    // check if any ancestor (excluding itself? spec: inside any ancestor git repo)
    let mut cur = path.parent();
    while let Some(p) = cur {
        if p.join(".git").exists() {
            return true;
        }
        cur = p.parent();
    }
    false
}

pub fn validate_backup_root(input: &Path) -> Result<PathBuf, String> {
    let real = resolve_root(input)?;
    if is_git_repo_root(&real) {
        return Err("Backup Root contains a .git entry and is blocked".to_string());
    }
    if inside_ancestor_git_repo(&real) {
        return Err("Backup Root is inside a git repository and is blocked".to_string());
    }
    Ok(real)
}

pub fn has_direct_git_child(dir: &Path) -> bool {
    dir.join(".git").exists()
}

pub fn scan(root: &Path) -> Result<(Vec<String>, ScanSummary, Vec<String>), String> {
    // returns (files relative paths, summary without scan_id, warnings already in summary)
    let mut files: Vec<String> = Vec::new();
    let mut skipped_repo_folders = 0usize;
    let mut skipped_symlinks = 0usize;
    let mut warnings: Vec<String> = Vec::new();
    let mut eligible_bytes: u64 = 0;
    let mut bytes_known = true;

    // recursive
    fn walk(
        dir: &Path,
        root: &Path,
        files: &mut Vec<String>,
        skipped_repo: &mut usize,
        skipped_sym: &mut usize,
        warnings: &mut Vec<String>,
        bytes: &mut u64,
        bytes_known: &mut bool,
    ) {
        // if this dir has direct .git child, prune as repo folder
        if has_direct_git_child(dir) && dir != root {
            *skipped_repo += 1;
            return;
        }
        // root itself checked by validate; but if root had .git blocked earlier.
        let entries = match fs::read_dir(dir) {
            Ok(e) => e,
            Err(e) => {
                warnings.push(format!("Unreadable directory {}: {}", dir.display(), e));
                return;
            }
        };
        for entry in entries {
            let entry = match entry {
                Ok(e) => e,
                Err(e) => {
                    warnings.push(format!("Unreadable entry: {}", e));
                    continue;
                }
            };
            let path = entry.path();
            let ft = match entry.file_type() {
                Ok(t) => t,
                Err(e) => {
                    warnings.push(format!("Cannot read file type {}: {}", path.display(), e));
                    continue;
                }
            };
            if ft.is_symlink() {
                *skipped_sym += 1;
                continue;
            }
            if ft.is_dir() {
                // check if direct child .git -> repo folder
                if path.join(".git").exists() {
                    *skipped_repo += 1;
                    continue; // prune
                }
                walk(&path, root, files, skipped_repo, skipped_sym, warnings, bytes, bytes_known);
            } else if ft.is_file() {
                let rel = match path.strip_prefix(root) {
                    Ok(r) => r.to_string_lossy().replace('\\', "/"),
                    Err(_) => continue,
                };
                files.push(rel);
                // cheap bytes
                if let Ok(meta) = fs::metadata(&path) {
                    *bytes += meta.len();
                } else {
                    *bytes_known = false;
                }
            } else {
                // other (fifo etc) skip
            }
        }
    }

    // root-level repo check already done by validate; but scan should also handle if root has .git? validate blocks. Still, if root itself has .git, treat as blocked not scan. We assume validated.
    if root.join(".git").exists() {
        return Err("Backup Root contains a .git entry".to_string());
    }
    walk(root, root, &mut files, &mut skipped_repo_folders, &mut skipped_symlinks, &mut warnings, &mut eligible_bytes, &mut bytes_known);

    files.sort();
    let summary = ScanSummary {
        scan_id: String::new(), // filled by caller
        eligible_count: files.len(),
        eligible_bytes: if bytes_known { Some(eligible_bytes) } else { None },
        skipped_repo_folders,
        skipped_symlinks,
        warnings: warnings.clone(),
    };
    Ok((files, summary, warnings))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    fn make_temp() -> TempDir { TempDir::new().unwrap() }

    #[test]
    fn blocks_root_with_git() {
        let t = make_temp();
        fs::create_dir(t.path().join(".git")).unwrap();
        assert!(validate_backup_root(t.path()).is_err());
    }

    #[test]
    fn scans_skips_repo_folder_and_symlinks() {
        let t = make_temp();
        let root = t.path();
        fs::write(root.join("a.txt"), "x").unwrap();
        // repo folder
        let repo = root.join("repo");
        fs::create_dir(&repo).unwrap();
        fs::create_dir(repo.join(".git")).unwrap();
        fs::write(repo.join("b.txt"), "y").unwrap();
        // symlink
        #[cfg(unix)]
        let _ = std::os::unix::fs::symlink(root.join("a.txt"), root.join("link.txt"));
        let (files, summary, _w) = scan(root).unwrap();
        assert!(files.contains(&"a.txt".to_string()));
        assert!(!files.iter().any(|f| f.starts_with("repo/")));
        assert_eq!(summary.skipped_repo_folders, 1);
        #[cfg(unix)]
        assert_eq!(summary.skipped_symlinks, 1);
    }

    #[test]
    fn includes_hidden_files() {
        let t = make_temp();
        let root = t.path();
        fs::write(root.join(".hidden"), "x").unwrap();
        let (files, _, _) = scan(root).unwrap();
        assert!(files.contains(&".hidden".to_string()));
    }
}