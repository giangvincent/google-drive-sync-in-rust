# Google Drive Backup Desktop App v1

## Problem Statement

As a personal computer user, I want a simple local desktop app to back up selected local files to my own Google Drive without dealing with Git history, complex sync setup, or credentials embedded in the app. I need confidence that only the files I intend to back up are considered, that existing files on Drive are not re-uploaded unnecessarily, and that I can pause and resume a backup without losing progress in a confusing way.

## Solution

Build a cross-platform desktop app (macOS, Windows, Linux) using Tauri v2 with a Rust backend and a simple web frontend. The app manages one Backup Job: one local Backup Root mapped to one Drive Backup Root. It uses a user-provided Google OAuth Desktop client configuration stored locally in an isolated app-managed rclone config, and it shells out to a system-installed `rclone` CLI for Preview Sync and Sync Run operations. The app owns local Scan rules, including the git-repo exclusion rule, and passes a frozen Eligible File list to rclone via `--files-from`. rclone owns remote comparison, transfer, retries, and skip behavior. The UI provides clear scan summaries, dry-run preview, live progress, pause/resume during an active session, and last-run/error summaries.

## User Stories

1. As a personal user, I want to install and run the app locally on macOS, Windows, or Linux, so that I can back up files from my desktop machine.
2. As a personal user, I want the app to manage one Backup Job, so that I can configure backup without complex multi-job setup.
3. As a personal user, I want to select a local Backup Root folder, so that I can choose which area of my machine to back up.
4. As a personal user, I want the app to block a Backup Root that contains a direct-child `.git` entry, so that I do not accidentally select a git repository root.
5. As a personal user, I want the app to block a Backup Root that is inside a git repository, so that I do not accidentally back up part of a repository.
6. As a personal user, I want any direct-child `.git` entry (directory or file) to mark a Repo Folder, so that repositories, worktrees, and submodules are excluded consistently.
7. As a personal user, I want entire Repo Folders skipped, so that git repository contents are not backed up.
8. As a personal user, I want the UI/docs to clearly state that git repo contents are not backed up, so that I understand the product behavior before running a Sync Run.
9. As a personal user, I want hidden files included unless excluded by scan rules, so that useful dotfiles outside git repos can be backed up.
10. As a personal user, I want symlinks skipped during Scan, so that backup behavior is predictable and avoids cycles or duplicate traversal.
11. As a personal user, I want unreadable files or directories skipped with warnings, so that a Scan can complete best-effort instead of failing entirely.
12. As a personal user, I want a Scan to produce an Eligible File summary, so that I can see what the app intends to consider for backup.
13. As a personal user, I want Scan summary counts for eligible files, eligible bytes when cheaply available, skipped Repo Folders, skipped symlinks, and warnings, so that I understand scan results quickly.
14. As a personal user, I want Scan to create a frozen Eligible File list, so that Preview Sync and Start Sync operate on a known set of files.
15. As a personal user, I want the app to invalidate a Scan on app restart, Backup Root change, Drive Backup Root change, auth/config change, or explicit Rescan, so that stale scans are not used accidentally.
16. As a personal user, I want Start Sync and Preview Sync disabled when Scan is invalid, so that I cannot run operations against stale input.
17. As a personal user, I want the app to detect whether `rclone` is installed in PATH, so that I know whether required prerequisites are available.
18. As a personal user, I want clear OS-specific install guidance and a Recheck action when `rclone` is missing, so that I can fix prerequisites myself.
19. As a personal user, I want rclone-dependent actions blocked when `rclone` is unavailable, so that the app does not fail ambiguously.
20. As a personal user, I want to provide my own Google OAuth Desktop `client_id` and `client_secret`, so that no credentials are embedded in the app or repository.
21. As a personal user, I want the app to store auth/config in an isolated app-managed rclone config, so that my default rclone config is never modified.
22. As a personal user, I want the app to use a fixed remote name `gdrive_backup` and `drive.file` scope, so that configuration is simple and predictable.
23. As a personal user, I want browser-based authentication from the app, so that I can sign in to Google Drive with minimal setup.
24. As a personal user, I want Sign out/Remove local config, so that I can clear local credentials/tokens from the app-managed config.
25. As a personal user, I want secrets/tokens kept only in the isolated app-managed config and never written to app state/logs, so that sensitive data exposure is minimized.
26. As a personal user, I want auth failures surfaced clearly with a Re-authenticate action, so that I can recover from expired or revoked access.
27. As a personal user, I want a default Drive Backup Root of `Backups/<machine-name>` that I can edit, so that I can start quickly but still control destination.
28. As a personal user, I want the Drive Backup Root to be a plain remote path relative to Drive root, so that destination configuration is simple.
29. As a personal user, I want local relative paths preserved under the Drive Backup Root, so that my backed-up folder structure matches my local structure.
30. As a personal user, I want Preview Sync as a dry-run, so that I can see what would be transferred or skipped before uploading.
31. As a personal user, I want Preview Sync to use the same frozen Eligible File list as Start Sync, so that preview results match the intended run input.
32. As a personal user, I want Preview Sync and Sync Run to use `rclone copy --dry-run`/`copy` with `--files-from`, so that scan rules are enforced exactly.
33. As a personal user, I want rclone to own remote comparison, upload decisions, and retries, so that the app uses proven transfer behavior.
34. As a personal user, I want Sync Run to be one-way update by size+mtime, so that new or changed local Eligible Files are uploaded and unchanged files are skipped.
35. As a personal user, I want changed local files to overwrite remote files, so that my backup reflects current local content.
36. As a personal user, I want remote-only files left alone, so that the app never deletes data from Drive.
37. As a personal user, I want no `sync` or destructive mirror behavior, so that remote-only files are never removed by this tool.
38. As a personal user, I want path collisions or type mismatches to fail the affected file and be surfaced in summary, so that one bad path does not silently corrupt or stop the whole run.
39. As a personal user, I want per-file errors to continue where possible, so that a Sync Run can complete best-effort.
40. As a personal user, I want live progress/stats during Preview Sync and Sync Run, so that I can see what is happening.
41. As a personal user, I want final run summaries with transferred/skipped/error counts and error details, so that I can understand the outcome.
42. As a personal user, I want last-run summary and error log persisted in app data dir, so that I can inspect what happened after closing the app.
43. As a personal user, I want Pause to stop the active `rclone` process during a Sync Run, so that I can interrupt a backup quickly.
44. As a personal user, I want Resume to rerun the same operation with the same frozen Eligible File list and settings in the same session, so that backup can continue without reconfiguring.
45. As a personal user, I want Resume wording limited to an active paused session, so that the app does not imply byte-level durable resume.
46. As a personal user, I want interrupted runs after restart to require Rescan and Start Sync, so that stale file lists are not reused across restart.
47. As a personal user, I want the app to explain that rerunning after restart is incremental because rclone skips unchanged files, so that I understand why Rescan+Start is safe.
48. As a personal user, I want Scan, Preview Sync, and Sync Run to be mutually exclusive, so that app state and file/process handling are predictable.
49. As a personal user, I want clear disabled/enabled button states by operation state, so that I know what actions are currently valid.
50. As a personal user, I want closing the app during an active Sync Run to prompt me to stop and quit or cancel, so that I can avoid ambiguous interrupted state.
51. As a personal user, I want an interrupted quit to kill the rclone child process and persist an interrupted last-run summary, so that next launch has accurate status.
52. As a personal user, I want Backup Root path resolution for symlink roots, so that scan identity is stable.
53. As a personal user, I want Backup Root invalidation/blocking if it becomes missing, unreadable, or git-repo-invalid before action, so that operations fail clearly.
54. As a personal user, I want app data/config/log paths isolated by OS conventions, so that cross-platform behavior is predictable.
55. As a personal user, I want ephemeral `--files-from` files stored in OS temp and cleaned up, so that temporary scan artifacts do not accumulate.
56. As a personal user, I want a simple single-window UI, so that I can understand and operate backup without learning a complex workflow.
57. As a personal user, I want status messaging that distinguishes Scan required, Preview ready, Running, Paused, Interrupted, Completed, and Failed states, so that I can trust what the app is doing.
58. As a personal user, I want errors and warnings copyable/visible in UI, so that I can troubleshoot or report problems.
59. As a personal user, I want the app to avoid special case-insensitive path normalization in v1 and surface collisions/errors, so that behavior remains simple and transparent.
60. As a personal user, I want documentation/source-build instructions, so that I can build and run the app locally on supported OSes.

## Implementation Decisions

- **Product shape**: v1 is a personal single-user desktop app with one Backup Job (one local Backup Root mapped to one Drive Backup Root). No profiles, queue, scheduling, watch mode, or bi-directional sync.
- **Stack**: Tauri v2 desktop shell, Rust backend commands/use-cases, simple web frontend. Target macOS, Windows, Linux; deliver source + local build instructions.
- **Domain vocabulary**: Use `GLOSSARY.md` terms (`Backup Job`, `Backup Root`, `Drive Backup Root`, `Eligible File`, `Preview Sync`, `Repo Folder`, `Repo Marker`, `Scan`, `Sync Run`) in code, UI labels, and docs.
- **ADR alignment**:
  - ADR 0001: any direct-child `.git` entry (dir or file) marks Repo Folder; skip entire Repo Folder. Backup Root blocked if it has direct-child `.git` or is inside any ancestor git repo (`.git` dir/file). UI/docs must clearly state git repo contents are not backed up.
  - ADR 0002: system-installed `rclone` CLI per run; app passes `--files-from`; rclone owns diff/existence/upload/retries. No RC daemon in v1.
  - ADR 0003: no embedded Google OAuth credentials; app-managed isolated rclone config in OS app data dir; fixed remote `gdrive_backup`; `drive.file` scope; browser auth; local-only secrets.
- **Test seams (confirmed)**:
  1. Primary seam: Tauri/Rust command/use-case boundary (`check_prereqs`, `save_auth_config`, `authenticate`, `scan_backup_root`, `preview_sync`, `start_sync`, `pause_sync`, `resume_sync`, `get_status`, `sign_out`, and supporting status/query commands as needed).
  2. Scanner seam: local scan/validation rule engine producing frozen Eligible File list + summary/warnings.
  3. Rclone adapter seam: process spawn/monitor/kill, CLI args, stats parsing, dry-run/copy, exit/error mapping.
  4. Local state/config seam: app-data state, last-run summary/error log, isolated rclone config path handling, temp files-from lifecycle.
- **Scanner rules**: resolve symlink Backup Root to real path; block invalid root (missing/unreadable/has `.git`/inside git repo). Walk descendants; if direct-child `.git` entry exists, mark Repo Folder and prune entire subtree. Skip symlinks. Include hidden files unless excluded by rules. Skip unreadable entries with warnings. Never upload `.git` entries.
- **Frozen scan model**: Scan writes an ephemeral `--files-from` temp file (relative paths) and in-memory/session metadata. Scan invalidated on restart, root/dest/auth/config change, or Rescan. Same list used by Preview Sync and Start Sync; Resume in same session reuses same list.
- **Rclone command contract** (initial, to pin in tests): use `rclone copy <backupRoot> <gdrive_backup:driveBackupRoot>` with `--config <appConfig>`, `--files-from <tempList>`, stats flags for machine-readable/parseable progress, and `--dry-run` for Preview Sync. No `sync`, no `--update`, no delete flags. Rclone defaults handle size+mtime comparison; local changed overwrites remote; remote-only untouched.
- **Operation state model** (prototype decision, trimmed):

```text
AppOperationState =
  | Idle
  | Scanning
  | ScanReady { scanId, stale: false }
  | ScanStale
  | Previewing { scanId }
  | Running { scanId, mode: "sync" }
  | Paused { scanId, interrupted: false }
  | Interrupted { requiresRescan: true }
  | Completed { runId }
  | Failed { runId? }

Rules:
- Scan/Preview/Start mutually exclusive.
- Pause only from Running.
- Resume only from Paused in same session; reruns same frozen files-from.
- Restart invalidates Scan; Interrupted after restart requires Rescan + Start.
```

- **Pause/resume**: Pause kills rclone child process; mark Paused. Resume spawns new rclone copy with same frozen files-from/settings. No byte-level durable checkpoint owned by app. After app restart/crash/quit interruption, require Rescan and Start Sync; UI must explain rerun is incremental because rclone skips unchanged files.
- **Process lifecycle**: one active child operation at a time. App quit during active sync prompts Stop-and-quit/Cancel; Stop kills child process, marks interrupted, persists summary.
- **State persistence**: app data dir stores app state (selected root, Drive Backup Root, last scan summary metadata, last run summary, UI-minimal prefs), last-run error log, and isolated `rclone.conf`. Temp dir stores ephemeral `--files-from`. No secrets/tokens in app state/logs.
- **Auth wizard**: fields `client_id`, `client_secret` (masked); actions Authenticate in Browser, Sign out/Remove local config, Re-authenticate. Write config only to isolated app-managed rclone config. Fixed remote `gdrive_backup`, `drive.file` scope. Never log secrets.
- **Drive Backup Root**: plain remote path relative to Drive root; default `Backups/<machine-name>`; editable; create-if-missing behavior delegated to rclone/path handling where possible; invalid paths surfaced clearly.
- **Error handling**: continue on per-file errors; record/surface failed files and reasons. Auth errors produce clear Re-authenticate CTA. Path collision/type mismatch fails affected file, continues. Missing/unreadable/invalid Backup Root blocks action with clear error.
- **UI**: single window. Sections: prerequisites/auth status, Backup Root picker, Drive Backup Root, Scan summary, Preview Sync, Start/Pause/Resume, live stats, warnings/errors, last-run summary. Buttons disabled by state. Wording avoids implying durable byte-level resume.
- **Non-goals enforced in UI/architecture**: no multiple jobs, no scheduler/watch, no remote delete/mirror, no keychain integration, no bundled rclone, no Drive browser picker.

## Testing Decisions

- **Good test qualities**: test external behavior and observable outcomes, not implementation details. Drive tests through the command/use-case boundary and seams. Assert on returned summaries/state transitions, emitted progress/status, generated args/contracts, filesystem effects in temp dirs, and user-visible error/warning states. Avoid brittle assertions on internal helper calls, exact UI markup, or rclone log formatting beyond stable parsed fields.
- **Primary seam tests (command/use-case boundary)**: cover prereq check, auth config save/auth/sign-out, backup root validation, scan invalidation, preview/start/pause/resume, restart interruption behavior, quit-during-run prompt decision handling, and status queries. Use fake scanner/rclone/state seams.
- **Scanner seam tests**: cover direct-child `.git` dir/file Repo Marker skipping whole Repo Folder; Backup Root blocked when it has `.git` or is inside ancestor git repo; symlink root resolution; symlink entries skipped; hidden files included; unreadable entries warn+continue; frozen files-from list content and deterministic relative paths.
- **Rclone adapter seam tests**: cover command construction (`copy`, `--dry-run`, `--config`, `--files-from`, stats flags, no `sync`, no `--update`); stdout/stats parsing; exit-code/error mapping; pause kills process; resume spawns new process with same args/list; per-file error continuation as surfaced by adapter contract.
- **Local state/config seam tests**: cover isolated config path usage, no writes to default rclone config, no secrets in app state/logs, last-run summary/error log persistence, temp files-from cleanup, scan invalidation on restart/input changes.
- **Integration slice (small, optional/later)**: a thin real-rclone smoke test behind an environment flag for CLI availability/parsing assumptions on supported OSes; not required for every unit run.
- **Prior art**: none in this repo yet. Follow existing Rust/Tauri testing conventions once codebase exists; prefer command-level integration tests with fake adapters over end-to-end GUI automation for v1.

## Out of Scope

- Multiple Backup Jobs/profiles, queues, or concurrent jobs.
- Scheduled, automatic, or filesystem-watch sync.
- Bi-directional sync, conflict resolution UI beyond surfacing errors, or remote-only deletion/mirror.
- Git repository content backup (Repo Folders are excluded by design).
- Byte-level durable resume/checkpoints owned by app; cross-restart frozen resume.
- Bundling/downloading rclone; strict minimum rclone version gate in v1.
- OS keychain/credential-manager secret storage.
- Drive folder browser/picker UI; only plain remote path input.
- Case-insensitive path normalization/collision repair.
- Encryption, version history, sharing/team features, mobile clients.
- Signed/notarized installers or CI release packaging pipeline in v1.

## Further Notes

- **Publishing status**: GitHub Issues is configured as tracker (`docs/agents/issue-tracker.md`) but no git remote/`gh` repository target is configured in this repo. This spec is written locally; publish to GitHub Issues with `ready-for-agent` when remote is configured.
- **Major product warning**: by confirmed decision, git repo contents are not backed up. This must be prominent in README/UI/onboarding.
- **Known limitations**: no cross-restart resume; rescan required after restart; no case-insensitive normalization; rclone behavior/output varies by version/OS and should be pinned/covered by adapter tests.
- **Open implementation facts (not product decisions)**: exact rclone stats/JSON flags and parser contract, exact auth command flow for `rclone` with isolated config, Windows process-tree kill behavior, OS app-data/temp path conventions, and whether to expose eligible-bytes cheaply during Scan.
