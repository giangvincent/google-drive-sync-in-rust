# Google Drive Backup

Tauri v2 desktop app (Rust backend + React frontend) to back up selected local files to your own Google Drive.

## Prerequisites

- Rust toolchain (rustup)
- Node.js + npm
- `rclone` installed and available in PATH

## Build & Run

```bash
npm install
npm run tauri dev
```

Production build:

```bash
npm run tauri build
```

## Notes

- Git repository contents are not backed up. Any folder containing a direct-child `.git` entry is excluded entirely.
- No credentials are embedded; provide your own Google OAuth Desktop client_id/client_secret in the app.