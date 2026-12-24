---
id: docket-p9m.19.18
title: "Closed ticket with a leftover unmerged branch still blocks builds"
type: bug
status: closed
priority: 2
parent: docket-p9m.19
blocked_by: []
related: []
supersedes: []
discovered_from: docket-p9m.19.12
labels: []
created: 2026-12-24
closed: 2026-12-24
close_reason: "merged #587 as 95bae44f9792765f56b9073db38e6d1b27c5e597"
stage: "end"
---

## For you
A closed ticket stops blocking other builds even when an old branch of it is still around, for example from a pull request that was closed without merging.

## Why now
2026-12-24: the Mac checks session checked docket-p9m.19.12 (installed at 2191c499) on a work project. Seven of eight stale blockers are gone. One closed ticket still blocks two other tickets in `unknown_footprint` verdicts (15:49-15:58Z). Its ticket closed on 2026-12-21; it has no worktree, no live terminal, and its build branch is gone with its pull request merged. A second branch, named `<kind>/<ticket-id>-<slug>`, still exists locally and on origin, from a second pull request that was closed unmerged. docket-p9m.19.12 releases a closed ticket's claim only when no branch is left, so this leftover branch probably keeps the claim alive (not yet proven).

## Touches
The release rule docket-p9m.19.12 added (`crates/docket-core/src/doc/loop_record.rs`, `crates/docket-core/src/slots/collision/git.rs`, `crates/docket-core/src/slots/reading.rs`): which branches count as a live build for a closed ticket. Reproduce first with a fixture: a closed ticket, its merged build branch deleted, and a second branch whose pull request was closed unmerged.

## Leaves alone
Claims of open tickets, including held ones, and of a closed ticket whose branch has an open pull request.

## How to check
- In the fixture, the closed ticket no longer blocks another build on the same files.
- A closed ticket whose leftover branch has an open pull request still blocks.
- verify-collisions passes.

## Risk or cost
Medium: collision claims decide slot grants.

## Visual change
No
