# ADR 0002: Use System rclone CLI as Transfer Engine

## Status
Accepted

## Context
The app needs cross-platform Google Drive upload, path preservation, existence/change detection, retries, and pause/resume behavior. Options considered included Google Drive API + custom upload logic, pure Rust transfer crates, embedded rclone, and shelling out to a user-installed rclone binary.

The user chose no credentials embedded in repo/binary, with their own client/config provided once locally, and accepted requiring system-installed rclone.

## Decision
Use system-installed `rclone` CLI invoked per run. The app detects `rclone` in PATH and shows installation guidance if missing. The app manages its own rclone config in OS app data dir and uses a fixed remote name (`gdrive_backup`). Diff/existence/upload decisions are owned by rclone. The app owns local scan rules and passes an eligible-file list via `--files-from`.

## Consequences
- Much smaller implementation scope: rclone handles retries, remote comparison, and upload behavior.
- Users must install rclone separately on macOS, Windows, and Linux.
- App behavior depends on rclone CLI availability, version, and output format; integration tests should pin/cover expected flags and parsing.
- Progress and pause are process-oriented: parse stats from CLI output, stop child process on Pause, rerun on Resume.
