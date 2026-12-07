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

pub const DEFAULT_EXCLUDES: &[&str] = &[".DS_Store", "Thumbs.db", "desktop.ini"];

pub fn has_direct_git_child(dir: &Path) -> bool {
    dir.join(".git").exists()
}

#[allow(dead_code)]
/// Minimal glob match supporting `*` and `?` on a basename.
pub fn glob_match(pattern: &str, name: &str) -> bool {
    // convert to bytes for simple DP
    let p: Vec<char> = pattern.chars().collect();
    let n: Vec<char> = name.chars().collect();
    let (plen, nlen) = (p.len(), n.len());
    // dp[i][j]: pattern[0..i] matches name[0..j]
    let mut dp = vec![vec![false; nlen + 1]; plen + 1];
    dp[0][0] = true;
    for i in 1..=plen {
        if p[i - 1] == '*' {
            dp[i][0] = dp[i - 1][0];
        } else {
            break;
        }
    }
    for i in 1..=plen {
        for j in 1..=nlen {
            if p[i - 1] == '*' {
                dp[i][j] = dp[i - 1][j] || dp[i][j - 1];
            } else if p[i - 1] == '?' || p[i - 1] == n[j - 1] {
                dp[i][j] = dp[i - 1][j - 1];
            }
        }
    }
    dp[plen][nlen]
}

#[allow(dead_code)]
pub fn is_excluded(name: &str, patterns: &[String]) -> bool {
    for pat in patterns {
        let pat = pat.trim();
        if pat.is_empty() { continue; }
        if glob_match(pat, name) { return true; }
    }
    false
}

pub fn scan(root: &Path, excludes: &[String], honor_gitignore: bool) -> Result<(Vec<String>, ScanSummary, Vec<String>), String> {
    use ignore::gitignore::GitignoreBuilder;

    let mut files: Vec<String> = Vec::new();
    let mut skipped_repo_folders = 0usize;
    let mut skipped_symlinks = 0usize;
    let mut warnings: Vec<String> = Vec::new();
    let mut eligible_bytes: u64 = 0;
    let mut bytes_known = true;

    // Build root matcher from global excludes (gitignore semantics).
    let mut root_builder = GitignoreBuilder::new(root);
    for pat in excludes {
        let pat = pat.trim();
        if pat.is_empty() { continue; }
        let _ = root_builder.add_line(None, pat);
    }
    let root_matcher = root_builder.build().unwrap_or_else(|_| ignore::gitignore::Gitignore::empty());

    fn build_dir_matcher(dir: &Path) -> Option<ignore::gitignore::Gitignore> {
        let mut builder = ignore::gitignore::GitignoreBuilder::new(dir);
        let mut any = false;
        for name in [".gitignore", ".ignore"] {
            let p = dir.join(name);
            if p.is_file() {
                if builder.add(&p).is_none() {
                    any = true;
                } else {
                    any = true;
                }
            }
        }
        if !any { return None; }
        builder.build().ok()
    }

    fn is_ignored(matchers: &[ignore::gitignore::Gitignore], rel: &Path, is_dir: bool) -> bool {
        let mut last: Option<bool> = None;
        for m in matchers {
            let mm = m.matched(rel, is_dir);
            match mm {
                ignore::Match::Ignore(_) => last = Some(true),
                ignore::Match::Whitelist(_) => last = Some(false),
                ignore::Match::None => {}
            }
        }
        last.unwrap_or(false)
    }

    fn walk(
        dir: &Path,
        root: &Path,
        files: &mut Vec<String>,
        skipped_repo: &mut usize,
        skipped_sym: &mut usize,
        warnings: &mut Vec<String>,
        bytes: &mut u64,
        bytes_known: &mut bool,
        honor_gitignore: bool,
        matchers: &mut Vec<ignore::gitignore::Gitignore>,
    ) {
        if has_direct_git_child(dir) && dir != root {
            *skipped_repo += 1;
            return;
        }
        let entries = match fs::read_dir(dir) {
            Ok(e) => e,
            Err(e) => {
                warnings.push(format!("Unreadable directory {}: {}", dir.display(), e));
                return;
            }
        };

        // push per-dir matcher if honor_gitignore and ignore file present
        let pushed = if honor_gitignore {
            // root-level handled by caller; for subdirs build matcher
            if dir != root {
                if let Some(m) = build_dir_matcher(dir) {
                    matchers.push(m);
                    true
                } else {
                    false
                }
            } else {
                false
            }
        } else {
            false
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
            let rel = match path.strip_prefix(root) {
                Ok(r) => r.to_path_buf(),
                Err(_) => continue,
            };
            if ft.is_dir() {
                if path.join(".git").exists() {
                    *skipped_repo += 1;
                    continue;
                }
                if is_ignored(matchers, &rel, true) {
                    continue;
                }
                walk(&path, root, files, skipped_repo, skipped_sym, warnings, bytes, bytes_known, honor_gitignore, matchers);
            } else if ft.is_file() {
                if is_ignored(matchers, &rel, false) {
                    continue;
                }
                let rel_str = rel.to_string_lossy().replace('\\', "/");
                files.push(rel_str);
                if let Ok(meta) = fs::metadata(&path) {
                    *bytes += meta.len();
                } else {
                    *bytes_known = false;
                }
            }
        }

        if pushed {
            matchers.pop();
        }
    }

    if root.join(".git").exists() {
        return Err("Backup Root contains a .git entry".to_string());
    }

    let mut matchers: Vec<ignore::gitignore::Gitignore> = vec![root_matcher];
    if honor_gitignore {
        if let Some(m) = build_dir_matcher(root) {
            matchers.push(m);
        }
    }

    walk(root, root, &mut files, &mut skipped_repo_folders, &mut skipped_symlinks, &mut warnings, &mut eligible_bytes, &mut bytes_known, honor_gitignore, &mut matchers);

    files.sort();
    let summary = ScanSummary {
        scan_id: String::new(),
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
        let (files, summary, _w) = scan(root, &[], true).unwrap();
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
        let (files, _, _) = scan(root, &[], true).unwrap();
        assert!(files.contains(&".hidden".to_string()));
    }
}