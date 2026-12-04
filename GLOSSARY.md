# Glossary

## Backup Job
A single configured backup: one local Backup Root mapped to one Drive Backup Root, with persisted settings and run history.

## Backup Root
The local folder selected by the user as the source of a Backup Job. If the Backup Root itself contains a direct-child `.git` directory, selection is blocked.

## Drive Backup Root
The folder in Google Drive where a Backup Job stores backed-up files. Defaults to `Backups/<machine-name>` and is editable. Local relative paths are preserved under this folder.

## Eligible File
A local file under the Backup Root that is included by the scan rules: not inside a skipped Repo Folder, not a symlink, and not excluded by the `.git`-only exclusion rule. Hidden files may be eligible.

## Preview Sync
A dry-run of the sync operation that reports what would be transferred or skipped without uploading files.

## Repo Folder
A directory whose direct child entry named `.git` is a directory or file. The entire Repo Folder is excluded from backup.

## Repo Marker
A direct-child entry named `.git`, whether directory or file. A `.git` file (such as a submodule/worktree pointer) also marks the parent as a Repo Folder.

## Scan
A local filesystem pass over the Backup Root that applies scan rules and produces an Eligible File summary and skip counts.

## Sync Run
One execution of the backup operation. A Sync Run may upload new or changed Eligible Files, skip unchanged files, report errors, and produce a run summary. Remote-only files are not deleted.
