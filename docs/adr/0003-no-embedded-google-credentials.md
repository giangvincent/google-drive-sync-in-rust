# ADR 0003: No Embedded Google OAuth Credentials

## Status
Accepted

## Context
Google Drive API access requires OAuth credentials. Embedding a developer-owned client ID/secret gives simpler end-user setup but places credentials in the distributed app/repo. Using rclone's built-in/shared client has retirement/rate-limit risk. The user explicitly chose no credentials in repo/app.

## Decision
Do not embed Google OAuth client credentials in source or binary. The app provides a first-run wizard where the user enters their own Google OAuth Desktop `client_id` and `client_secret`. The app writes an app-managed rclone config in the OS app data directory, uses fixed remote `gdrive_backup`, scope `drive.file` (non-sensitive; only files the app creates), and runs browser auth. Credentials/tokens remain local. The GCP project should be set to Personal mode (single owner) to avoid the unverified-app block and 7-day token expiry.

## Consequences
- No Google client credentials are shipped in the repository or app artifact.
- First-run setup requires the user to create/provide their own Google OAuth client.
- The app stores sensitive config locally (client secret/token) in app data dir with tightened permissions where practical; this matches rclone trust model but is a local security responsibility.
- Support/docs must explain GCP Desktop OAuth client setup clearly.
