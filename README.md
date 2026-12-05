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
3. Configure the OAuth consent screen (External or Internal) and add your account as a test user if needed.
4. Create credentials → OAuth client ID → Application type: Desktop app.
5. Copy the generated Client ID and Client secret into the app's Auth section.
6. In the app, click Authenticate to complete browser-based sign-in.

If you see `Error 403: access_denied`, add your Google account as a Test user on the OAuth consent screen (APIs & Services → OAuth consent screen → Test users), or publish the app.

Keep the client secret local; it is stored only in the app-managed rclone config.

## Notes

- Git repository contents are not backed up. Any folder containing a direct-child `.git` entry is excluded entirely.
- No credentials are embedded; provide your own Google OAuth Desktop client_id/client_secret in the app.