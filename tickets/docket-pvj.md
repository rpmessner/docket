---
id: docket-pvj
title: "Wayfinder map tickets get a map pickup instead of waiting for a build"
type: task
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-18
closed: 2026-12-19
close_reason: "Merged as pull request 388."
stage: "end"
---

## For you
Wayfinder map tickets (labels wayfinder:research, wayfinder:prototype, wayfinder:grilling, wayfinder:task) that have Go show in docket ready --go as 'map' work for the owner-chat map session, not as unclaimed or waiting for a build slot, and they no longer send '[docket] ready' wakes to the coordinator or count toward the build limit.
## Why now
Raised by docket-chat through the skills coordinator: those tickets are worked by the owner-chat map session, which can't claim them (status changes are coordinator-only), so they sit as unclaimed work and wake the coordinator for nothing. Skills side: sk-ko3 makes go-state.py and the stall hook skip them.
## Touches
Pickup in docket ready --go and the window's Go queue (a new 'map' pickup for wayfinder:* labels), capacity's queue, and ready wakes.
## Leaves alone
Who may change ticket status (coordinator only stays); tickets without wayfinder labels.
## How to check
In a scratch repo, a Go ticket labelled wayfinder:research shows pickup 'map', isn't in capacity's queue and sends no ready wake; an unlabelled Go ticket is unchanged.
## Risk or cost
Small; the pickup values are read by go-state.py, which must accept 'map' (sk-ko3).
## Visual change
No

## Notes
- 2026-12-18 docket: Backlog: Created without an approved epic
