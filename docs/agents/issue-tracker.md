# Issue Tracker

- **Tracker**: GitHub Issues
- **Repository**: `giangvincent/google-drive-sync-in-rust` (https://github.com/giangvincent/google-drive-sync-in-rust.git)
- **CLI**: `gh`
- **PRs as request surface**: off (default). Do not treat external PRs as triage queue items unless this flag is explicitly flipped on.

## Workflow

- Create/read/update issues with GitHub Issues via `gh`.
- Skills that publish specs/tickets should target GitHub Issues and apply the configured triage labels.
- If a GitHub remote is added later, update this file with the owner/repo.

## Wayfinding operations

Used by `/wayfinder`. The **map** is a single issue with **child** issues as tickets.

- **Map**: a single issue labelled `wayfinder:map`, holding the Notes / Decisions-so-far / Fog body. `gh issue create --label wayfinder:map`.
- **Child ticket**: an issue linked to the map as a GitHub sub-issue. Labels: `wayfinder:<type>` (`research`/`prototype`/`grilling`/`task`). Once claimed, the ticket is assigned to the driving dev.
- **Blocking**: GitHub's **native issue dependencies**. Add an edge with `gh api --method POST repos/<owner>/<repo>/issues/<child>/dependencies/blocked_by -F issue_id=<blocker-db-id>`. A ticket is unblocked when every blocker is closed.
- **Frontier query**: list the map's open children, drop any with an open blocker or an assignee; first in map order wins.
- **Claim**: `gh issue edit <n> --add-assignee @me`, the session's first write.
- **Resolve**: `gh issue comment <n> --body "<answer>"`, then `gh issue close <n>`, then append a context pointer (gist + link) to the map's Decisions-so-far.
