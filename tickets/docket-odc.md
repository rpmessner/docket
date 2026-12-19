---
id: docket-odc
title: "docket stalled accounts map pickup work to its map, not 'Nothing is working on this'"
type: task
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-19
closed: 2026-12-19
close_reason: "Merged as pull request 390."
stage: "end"
---

## For you
After docket-pvj, Go tickets on a wayfinder map show pickup `map`. But `docket stalled` still lists them as 'Nothing is working on this', so the coordinator's stall hook keeps flagging decisions that the map's coordinator works through. Account them like other known waits: kind `map`, naming the map epic.
## Why now
Follow-up to docket-pvj (#388), from the skills coordinator: go-state.py already handles `map` (sk-ko3); the stall hook only reads `docket stalled --json` rows of kind `stalled`, so this docket change is the whole fix.
## Touches
crates/docket-core/src/stalled.rs accounting, its CLI JSON, tests.
## Leaves alone
Pickup rules, capacity, wakes.
## How to check
A Go `wayfinder:research` ticket under a map: `docket stalled --json` shows accounted.kind `map` with the map ID, not `stalled`.
## Risk or cost
Low.
## Visual change
No

## Notes
- 2026-12-19 docket: Backlog: Created without an approved epic
