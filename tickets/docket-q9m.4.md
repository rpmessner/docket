---
id: docket-q9m.4
title: "Stopped and unreported builds show in docket stalled"
type: task
status: closed
priority: 2
parent: docket-q9m
blocked_by: ["docket-n0r.10","fm-0v5.13"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-26
closed: 2026-12-29
close_reason: "Not needed: it moved logic out of go-state.py, launch.py or closeout.py, which are deleted; owner accepted closing these leftovers (sk-q-c1de45b49169500b, instruction e68ad1cbaefa on docket-q9m)"
---

## For you
`docket stalled` names builds that stopped without a report, or whose report is newer than its review, so go-state.py stops checking terminals and report files itself.

## Why now
Row 2 of sk-hcd. go-state.py reads `hc ls` and each build's loop.md, brief and report times (`unreported`, `stopped_builds`, `report_newer_than_brief`, `stopped_outside_stalled`). `docket stalled` already reads terminals (docket may read Herdr labels). After docket-n0r.10. Each move runs as one chain: docket ships the command, dotfiles' guards accept both forms, foreman and skills switch their callers and leave a forwarding script with the same output, dotfiles drops the old name, and skills deletes the forwarder.

## Touches
- `docket stalled`: stopped and unreported builds, with the same kinds go-state uses (turn_ended, build_blocked, build_error, unreported)

## Leaves alone
- Starting or stopping anything in Herdr
- The go-state fields in the previous ticket

## How to check
Tests: fixtures for each kind give the same rows go-state.py gives; Herdr missing is reported, not fatal.

## Risk or cost
Medium: Herdr reads must stay optional.

## Visual change
No

## Notes
- 2026-12-26 docket: Backlog: Created without an approved epic
- 2026-12-26 user: Dotfiles (dot-uef) takes exact verb names from 'docket contract --json': this ticket also lists its command, flags and new JSON fields there. Done when includes the contract entry.
- 2026-12-26 docket: Backlog: Deferred by request
- 2026-12-26 user: Paused by the owner (docket-q-17473c1bcaec1cde, instruction 9a42ce367b83): back to its current approval when fm-0v5.13 closes; the foreman coordinator will say so.
