---
id: docket-q9m.3
title: "Go queue: hold state, finished epics, board-limit holds and research send-backs in ready --go"
type: task
status: open
priority: 2
parent: docket-q9m
blocked_by: ["docket-n0r.10"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-26
closed: null
close_reason: null
---

## For you
`docket ready --go --json` tells a coordinator everything about the Go queue that is in docket's records, so go-state.py stops working it out.

## Why now
Row 2 of sk-hcd. go-state.py works out hold aging and clearability, finished epics, board-limit holds and research send-backs from docket's JSON (skills `dispatch/scripts/go-state.py`: `hold_state`, `finished_epics`, `board_limit_holds`, `research_send_backs`). After docket-n0r.10, because the sk-04s settings work changes the same code. Each move runs as one chain: docket ships the command, dotfiles' guards accept both forms, foreman and skills switch their callers and leave a forwarding script with the same output, dotfiles drops the old name, and skills deletes the forwarder.

## Touches
- `docket ready --go --json`: new fields for these four facts, matching go-state's output

## Leaves alone
- Pickup values that exist today
- The /tmp space check, which stays in skills
- Herdr reads (the next ticket)

## How to check
Tests: each field matches go-state.py's answer for the same fixture records.

## Risk or cost
Small; new fields only.

## Visual change
No

## Notes
- 2026-12-26 docket: Backlog: Created without an approved epic
- 2026-12-26 user: Dotfiles (dot-uef) takes exact verb names from 'docket contract --json': this ticket also lists its command, flags and new JSON fields there. Done when includes the contract entry.
