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

## Getting a Google OAuth client_id and client_secret

1. Go to Google Cloud Console → create/select a project.
2. Enable the Google Drive API for the project.
3. Configure the OAuth consent screen. Set publishing status to **Personal mode** (single owner) to avoid the "unverified app" block and 7-day token expiry. Avoid Testing mode unless you need multi-account testing.
4. Create credentials → OAuth client ID. Recommended type: **Desktop app** (no redirect URI registration needed).
5. If you use type **Web application** instead, add `http://127.0.0.1:53682/` under "Authorized redirect URIs".
6. Copy the generated Client ID and Client secret into the app's Auth section and click Save.
7. Click Authenticate; a browser window opens — complete sign-in.

Notes on scope: this app requests the `drive.file` scope (only files it creates), which is non-sensitive and needs no Google verification. Do not change it to `drive` unless you must read pre-existing files in Drive.

If you see `Error 403: access_denied`, add your Google account as a Test user on the OAuth consent screen (APIs & Services → OAuth consent screen → Test users), or publish the app.

Keep the client secret local; it is stored only in the app-managed rclone config.

## Notes

- Git repository contents are not backed up. Any folder containing a direct-child `.git` entry is excluded entirely.
- `.DS_Store`, `Thumbs.db`, and `desktop.ini` are skipped by default. Exclusion patterns use gitignore syntax (files and folders; trailing `/` for directories, `*`/`**` wildcards, `!` to re-include). Edit them in the app's Exclusions section. Existing `.gitignore`/`.ignore` files in folders are honored automatically.
- No credentials are embedded; provide your own Google OAuth Desktop client_id/client_secret in the app.