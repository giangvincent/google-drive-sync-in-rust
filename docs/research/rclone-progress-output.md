# Research: rclone `copy` progress and stats output format

Ticket: https://github.com/giangvincent/google-drive-sync-in-rust/issues/9 (map: #8)
Rclone version tested: `rclone v1.76.0` (darwin/arm64), `/opt/homebrew/bin/rclone`.

## Command shape tested

Mirrors `rclone::copy_args` in `src-tauri/src/rclone.rs`:

```
rclone copy <backup_root> <dest> \
  --config <config> \
  --files-from <files-from.txt> \
  --stats 1s \
  --stats-one-line \
  [--dry-run]
```

For local reproduction the destination was a local path (no network) and, to force real byte transfer instead of an instant server-side clone, `--local-no-clone` plus `--bwlimit` were added in some runs. Those additions do not change the stats line format.

## Stream routing

- **stdout**: empty in every run. rclone writes no progress to stdout.
- **stderr**: all progress, per-file, and error lines. Also the `NOTICE: Config file ... not found - using defaults` line and any `ERROR :` lines.
- Exit code: `0` on success, non-zero on failure (e.g. `3` for source-not-found, `1` for a failed file).

## Critical finding: with the flags as currently shipped, NO progress is emitted

Default `--log-level` is `NOTICE`; default `--stats-log-level` is `INFO`. Stats lines are emitted at `INFO` level, which is filtered out by the `NOTICE` default. Consequence: a run using exactly `--stats 1s --stats-one-line` (as in `copy_args`) prints **nothing but the config notice** to stderr and stdout stays empty. The UI's `rclone-progress` listener therefore receives no progress lines and the run appears stalled.

To make stats visible without raising global verbosity, add `--stats-log-level NOTICE` to `copy_args` (or pass `-v`). This keeps per-file `INFO` lines suppressed while letting stats through at `NOTICE` level. All sample lines below were captured with `--stats-log-level NOTICE`.

## In-flight stats line (one per `--stats` interval, default 1s)

Captured with `--stats-one-line`:

```
2026/12/07 14:42:15 NOTICE:     3.984 MiB / 224.113 MiB, 2%, 0 B/s, ETA - (xfr#1/6)
2026/12/07 14:42:16 NOTICE:     6.984 MiB / 224.113 MiB, 3%, 3.492 MiB/s, ETA 1m2s (xfr#1/6)
2026/12/07 14:42:18 NOTICE:    11.984 MiB / 224.113 MiB, 5%, 3.328 MiB/s, ETA 1m3s (xfr#1/6)
```

Shape (after the rclone log prefix `YYYY/MM/DD HH:MM:SS LEVEL: `):

```
    <done> / <total>, <pct>%, <rate>, ETA <eta> [(xfr#<n>/<total_files>)]
```

- `<done>`, `<total>`: human-readable sizes (MiB/GiB).
- `<pct>`: integer percent of bytes.
- `<rate>`: `0 B/s` when stalled/finished chunk, otherwise `N.NNN MiB/s`.
- `ETA -` while unknown / at start; `ETA 0s` on completion.
- Optional `(xfr#1/6)` suffix appears while a transfer is in progress and is dropped on the final line.

The line is rewritten in place on a real terminal, but when stderr is a pipe (as in `spawn_command`, which sets `Stdio::piped()`), rclone emits each update as a **separate line** terminated by `\n`. Good for line-based parsing.

## Final stats line

With `--stats-one-line`, the last update is another stats line ending at 100%:

```
2026/12/07 14:43:02 NOTICE:     9.537 MiB / 9.537 MiB, 100%, 5.996 MiB/s, ETA 0s
```

There is **no separate transferred-file count breakdown** in one-line mode. (Without `--stats-one-line`, rclone instead prints a multi-line block including `Transferred: 1 / 1, 100%`, `Checks:`, `Server Side Copies:`, `Elapsed time:`.) Therefore accurate transferred/skipped/error counts cannot be derived from the progress stream alone; they must come from rclone's exit status plus `ERROR :` lines, or by dropping `--stats-one-line` and parsing the final block.

## Per-file lines (only with `-v`/`--verbose`; suppressed at default NOTICE)

```
2026/12/07 14:41:49 INFO  : a.txt: Copied (server-side copy)
2026/12/07 14:41:49 INFO  : file1.bin: Copied (server-side copy)
```

These are `INFO` level and are **not** emitted under the current default verbosity, so the app cannot rely on them unless it adds `-v`.

## Error lines

Errors are clearly distinguishable by their log level and `ERROR` prefix:

```
2026/12/07 14:43:20 ERROR : Local file system at /tmp/does-not-exist-xyz: error reading source root directory: directory not found
2026/12/07 14:43:20 ERROR : Attempt 1/3 failed with 1 errors and: directory not found
2026/12/07 14:43:26 ERROR : secret.txt: Failed to copy: couldn't copy from .../secret.txt to .../secret.txt....partial: errno -1
2026/12/07 14:43:20 NOTICE: Failed to copy: directory not found
```

- Per-file failures: `ERROR : <path>: Failed to copy: <reason>` (retried up to 3 times, emitting an `Attempt N/3 failed with K errors and: ...` line each retry).
- Fatal/setup failures: `ERROR : <backend>: error reading source root directory: ...`.
- Terminal summary on failure: `NOTICE: Failed to copy: <reason>`.
- Progress/stats lines never use the `ERROR` level, so filtering by the `ERROR` token (or by rclone's level field) separates errors from progress.

## Does output stall?

- **With the shipped flags (no `--stats-log-level`): yes, effectively.** Only the config notice is printed; no stats lines ever appear. This is the main stall risk for the UI.
- **With `--stats-log-level NOTICE`:** a line is emitted at least every `--stats` interval (1s) during active transfer. During idle phases (initial listing, hashing, retries/backoff) output can pause for longer than 1s; rclone does not emit a line until the next stats tick after work resumes.
- **Fast runs:** if the whole copy finishes in under 1s, only the final 100% line (and possibly none if it finishes before the first tick) is printed.
- **Pipe buffering:** because the app pipes stderr, each stats update arrives as a discrete `\n`-terminated line; no terminal-in-place rewriting occurs, so the frontend's line reader works as-is.

## Parsing notes for the app

1. Read **stderr** for progress (stdout is empty).
2. Treat a line as progress if, after the `LEVEL:` prefix, it matches `\s*[\d.]+\s*\w+\s*/\s*[\d.]+\s*\w+,\s*\d+%,`.
3. Treat a line as an error if its level is `ERROR` (or it contains `ERROR :`); collect these into `error_details` instead of treating them as progress. Do not count stats lines as errors (current code in `do_run` pushes every non-empty stderr line into `errors`, which overcounts).
4. Transferred/skipped counts are not available from one-line stats; either parse the final multi-line block (drop `--stats-one-line`) or keep counts at 0 and rely on exit status + error count.
5. To actually receive progress, add `--stats-log-level NOTICE` to `copy_args`.

## Sources

- Local experiment: `/opt/homebrew/bin/rclone` v1.76.0, commands above, captured stderr samples.
- `rclone help flags` (`--stats`, `--stats-one-line`, `--stats-log-level`, `--log-level`, `-v`).
- `src-tauri/src/rclone.rs::copy_args`, `src-tauri/src/commands.rs::do_run`.