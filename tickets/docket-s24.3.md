---
id: docket-s24.3
title: "Fetch check results and files only for pull requests whose head changed"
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
close_reason: "Merged in #606: cheaper pull request list reads"
stage: "end"
---

## For you
Each pull request list read costs fewer GitHub points: check results and file lists are fetched only for pull requests whose head changed since the last read.

## Why now
The window lists with `--limit 1000` and nested check rollups and files for every pull request on every read (`forge.rs`). The docket-zoc audit derived about 4.4 points per list read.

## Touches
- The window's pull request list query and cache (`crates/docket-window/src/pulls/forge.rs` and its cache)

## Leaves alone
- How often reads happen (a separate ticket)
- The rows the Pull requests screen shows

## How to check
With one open pull request, points per read (`rate_limit` before and after) drop, and the rows shown are unchanged, including after a push changes the head.

## Risk or cost
A stale cache could show old check results; a head change must always refetch.

## Visual change
No

## Details
Audit: `notes/2026-12-25-research-github-usage.md`, proposed ticket 3.

## Notes
- 2026-12-25 docket: Backlog: Created without an approved epic
