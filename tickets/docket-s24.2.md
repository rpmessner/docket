---
id: docket-s24.2
title: "Stop reading pull requests for repos nobody is looking at"
type: task
status: closed
priority: 2
parent: docket-s24
blocked_by: []
related: []
supersedes: []
discovered_from: docket-zoc
labels: []
created: 2026-12-25
closed: 2026-12-25
close_reason: "Merged in #604: idle Pull requests reads back off"
stage: "end"
---

## For you
Docket stops reading pull requests every minute for repos nobody is looking at: parked repos and repos whose Pull requests screen is closed. Opening the screen reads at once.

## Why now
The docket-zoc audit found `fetch_pulls` ticks every readable repo every 60 seconds (`pulls.rs`, `PERIOD` in `refresh.rs`), including parked repos, and measured one window at about 1,570 GraphQL points an hour.

## Touches
- The window's pull request refresh schedule (`crates/docket-window/src/pulls.rs`, `pulls/refresh.rs`)

## Leaves alone
- Reads the coordinator and Go queue need: pickup and merge checks keep reading when asked
- The fields read (a separate ticket)

## How to check
With a parked repo and the Pull requests screen closed, no `gh pr list` runs for it for 10 minutes; opening the screen reads at once; GraphQL points per hour with one idle window fall well below the 2026-12-25 measurement.

## Risk or cost
Whatever still reads pull requests in the background (Go pickup, wake checks) must keep working; list those readers before cutting.

## Visual change
No

## Details
Audit: `notes/2026-12-25-research-github-usage.md`, proposed ticket 2.

## Notes
- 2026-12-25 docket: Backlog: Created without an approved epic
