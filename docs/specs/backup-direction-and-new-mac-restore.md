# Backup Direction and New-Mac Restore (Finding)

## Problem Statement

Users setting up a new MacBook need to know whether pressing "Start Sync" in this app can bring existing Google Drive backup files down to the new machine.

## Finding

The current app is backup-only (local -> Google Drive). It does not restore or download files from Google Drive to local storage.

Evidence in current implementation/spec:

- `Start Sync` runs `rclone copy <Backup Root> gdrive_backup:<Drive Backup Root>` with the app-managed rclone config and a frozen `--files-from` eligible-file list (`src-tauri/src/rclone.rs:45-90`, `src-tauri/src/commands.rs:308-333`).
- `rclone copy` compares source and destination by size and modification time by default. Unchanged files are skipped; changed/new local files are uploaded; remote-only files are not deleted. No `sync`/mirror/delete flags are used.
- The app exposes only scan/preview/start/pause/resume controls. There is no restore, download, or Drive -> local action (`src/App.tsx:161-173`).
- `docs/specs/google-drive-backup-v1.md` defines Sync Run as one-way upload/update by size+mtime and explicitly keeps remote-only files untouched.

## Implication for New MacBook Setup

Pressing "Start Sync" on a new MacBook will not populate that MacBook from Drive. It will attempt to back up the new MacBook's selected local Backup Root to the configured Drive Backup Root:

- Files already in Drive with matching size+mtime are skipped (not re-uploaded).
- Local files missing from Drive are uploaded.
- Local files changed/newer on the Mac are uploaded (overwriting the remote copy for that path).
- Existing Drive backup files are not downloaded to the Mac.

This means Start Sync is the wrong action for restoring an existing backup onto a replacement machine.

## Decision (v1)

Restore to a new machine is out of scope for the app in v1. Users must restore manually outside the app.

## Manual Restore Options (Outside App)

- Google Drive web UI: download the backup folder/files to the new Mac.
- `rclone` CLI (user-managed): copy from Drive to a local folder. This requires rclone installed on the new Mac and valid Google Drive credentials/config (this app's auth is stored in an isolated app-managed rclone config, not your default rclone config). Example shape:

```bash
rclone copy "gdrive_backup:<Drive Backup Root>" "/path/on/new-mac" --config "<app-managed-rclone.conf>" --progress
```

Before running a manual restore, verify the config path, remote name (`gdrive_backup`), source Drive path, and local destination path. Use dry-run first if unsure.

## Out of Scope

- In-app "Restore" / "Download from Drive" action.
- Reverse sync direction (Drive -> local) in Start Sync.
- Bidirectional sync or conflict resolution.
- Automatic new-machine migration workflow.

## Related

- `docs/specs/google-drive-backup-v1.md`
- `docs/adr/0002-rclone-cli-transfer-engine.md`
- `docs/adr/0003-no-embedded-google-credentials.md`
