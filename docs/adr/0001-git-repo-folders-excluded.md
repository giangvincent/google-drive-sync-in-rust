# ADR 0001: Exclude Entire Git Repository Folders

## Status
Accepted

## Context
The app backs up files from a user-selected local Backup Root to Google Drive. The user explicitly requested that any folder containing a `.git` folder be skipped as a parent folder, not just skipping the `.git` directory contents.

The alternative is to back up repository working-tree files while excluding only `.git` history. That preserves source files but conflicts with the stated requirement and changes product scope.

## Decision
Any direct-child entry named `.git`, whether directory or file, marks a Repo Folder. The entire Repo Folder is excluded from Scan and Sync Run operations. If the selected Backup Root itself contains a direct-child `.git` entry, the app blocks that root selection with a clear error.

## Consequences
- Files inside git repositories/worktrees/submodules under the Backup Root are not backed up. This is a major product behavior and must be stated clearly in UI/docs.
- Scan rule simple: detect direct-child `.git` entry (dir or file), prune that subtree.
- Reversing this decision changes user expectations and backup coverage; treat as product behavior change, not refactor.
