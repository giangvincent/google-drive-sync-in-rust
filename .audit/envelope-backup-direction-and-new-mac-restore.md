---
version: 1
updated_at: 2026-12-08T03:41:10Z
goal: "Verify and record the spec for backup direction and new-Mac restore limitation"
acceptance_criteria:
  - "The spec exists at docs/specs/backup-direction-and-new-mac-restore.md and states Start Sync is backup-only (local -> Google Drive) and does not restore/download Drive files to a new Mac."
  - "The spec states restore to a new machine is out of scope for v1."
  - "The spec lists manual restore options (Google Drive web UI; rclone CLI with --config caveat) and out-of-scope items."
scope:
  in:
    - "Documentation of backup direction and new-Mac restore limitation"
  non_goals:
    - "Code changes"
    - "New features in the app"
changed_surface:
  - "docs/specs/backup-direction-and-new-mac-restore.md"
constraints_risks:
  - "Manual rclone restore requires correct config path, remote name, source Drive path, and local destination path."
artifact_bundle:
  diff: "docs/specs/backup-direction-and-new-mac-restore.md"
  proof_record: ".audit/envelope-backup-direction-and-new-mac-restore.md"
  feature_map: ".audit/feature-map.md"
  judge_verdict: ".audit/judge-verdict.md"
  gate_cards: []
  correction_records: []
  revised_plan: null
gate_status:
  current_phase: done
  blocked: false
  reason: null
---

# Shared envelope: backup-direction-and-new-mac-restore

## Goal

Verify and record the spec for backup direction and new-Mac restore limitation.

## Acceptance criteria

- The spec exists at `docs/specs/backup-direction-and-new-mac-restore.md` and states Start Sync is backup-only (local -> Google Drive) and does not restore/download Drive files to a new Mac.
- The spec states restore to a new machine is out of scope for v1.
- The spec lists manual restore options (Google Drive web UI; rclone CLI with `--config` caveat) and out-of-scope items.

## Scope / non-goals

In:
- Documentation of backup direction and new-Mac restore limitation

Non-goals:
- Code changes
- New features in the app

## Changed surface

- `docs/specs/backup-direction-and-new-mac-restore.md`

## Constraints & risks

- Manual rclone restore requires correct config path, remote name, source Drive path, and local destination path.

## Artifact bundle

- diff: `docs/specs/backup-direction-and-new-mac-restore.md`
- proof_record: `.audit/envelope-backup-direction-and-new-mac-restore.md`
- feature_map: `.audit/feature-map.md`
- judge_verdict: `.audit/judge-verdict.md`
- gate_cards: []
- correction_records: []
- revised_plan: null

## Gate status

Current phase: done. Blocked: false.

## Proof record

Verify run: 2026-12-08T03:45:00Z — scope: docs/specs/backup-direction-and-new-mac-restore.md — result: pass

### AC1: The spec exists at docs/specs/backup-direction-and-new-mac-restore.md and states Start Sync is backup-only (local -> Google Drive) and does not restore/download Drive files to a new Mac.
- Check: substring assertions on spec text for "The current app is backup-only (local -> Google Drive)" and "does not restore or download files from Google Drive to local storage", plus spec file existence.
- Observed result: both substrings present; spec file exists.
- Evidence: docs/specs/backup-direction-and-new-mac-restore.md:9
- Status: pass

### AC2: The spec states restore to a new machine is out of scope for v1.
- Check: substring assertion on spec text.
- Observed result: substring present.
- Evidence: docs/specs/backup-direction-and-new-mac-restore.md:31
- Status: pass

### AC3: The spec lists manual restore options (Google Drive web UI; rclone CLI with --config caveat) and out-of-scope items.
- Check: substring assertions on spec for "Manual Restore Options (Outside App)", "Google Drive web UI: download the backup folder/files to the new Mac.", the rclone example with `--config "<app-managed-rclone.conf>"`, and "## Out of Scope".
- Observed result: all substrings present.
- Evidence: docs/specs/backup-direction-and-new-mac-restore.md:33,35,39,44
- Status: pass

### Changed surface check: docs/specs/backup-direction-and-new-mac-restore.md
- Check: file existence.
- Observed result: file exists.
- Evidence: docs/specs/backup-direction-and-new-mac-restore.md
- Status: pass
