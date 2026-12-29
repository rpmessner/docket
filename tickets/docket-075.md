---
id: docket-075
title: "Stalled: same-repo Backlog blockers and the window read open owner asks too"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: docket-vbd
labels: []
created: 2026-12-26
closed: 2026-12-27
close_reason: "Stalled reasons cover same-repo Backlog blockers and open owner asks; merged in #625"
stage: "end"
---

## For you
A Go ticket blocked by a Backlog ticket in the same repo, with an open owner ask naming that blocker, shows as waiting on you, not stalled. The window's stalled list agrees with `docket stalled`.

## How to check
Tests: a same-repo Backlog blocker named by an open step or question is blocked_by with the ask's ID; the window's Go/stalled view gives the same accounting as the CLI for the cross-repo case docket-vbd fixed (crates/docket-window/src/go/pickup.rs passes no foreign asks today).

## Visual change
No

## Notes
- 2026-12-26 docket: Backlog: Created without an approved epic
- 2026-12-26 user: Reviewed; publish waits for docket-cfm, which fixes the gate_locks test (live_orphaned_holder_is_resolved_via_proc_fd) that failed the docket-ivk and docket-n0r.12 publishes. Coordinator stopped the queued publish to save gate time; republish after docket-cfm merges.
