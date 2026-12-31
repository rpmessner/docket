---
id: docket-skc.6
title: "Replace Command::new(\"date\") in docket-platform with native Rust date formatting"
type: chore
status: closed
priority: 2
parent: docket-skc
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-31
closed: 2026-12-31
close_reason: "PR #728 at b2547af1ba4b71030b95eb416498ea885371e426 formats local dates with Jiff. scripts/gate.sh passed locally; rerun every step separately to leave each its own runner timeout."
---

## For you
`docket` formats today's local date (`YYYY-MM-DD`) in-process in Rust instead of spawning `/usr/bin/date +%F`.

## Why now
`crates/docket-platform/src/lib.rs:162` shells out to `Command::new("date").arg("+%F").output()` just to get the local ISO date, even though the workspace already depends on `jiff`.

## Touches
- `crates/docket-platform/src/lib.rs` (`local_date`) and its callers.
- Unit tests verifying `YYYY-MM-DD` formatting without spawning `date`.

## Leaves alone
- Other platform subprocess calls (`git`, `hc`, `gh`).

## How to check
- `scripts/gate.sh` passes.
- `rg 'Command::new\("date"\)' crates/` returns no hits.

## Risk or cost
Low; trivial drop-in replacement.

## Visual change
No
