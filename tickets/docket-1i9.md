---
id: docket-1i9
title: "Unparking sends a '[docket] unparked' notice to the coordinator"
type: feature
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: docket-8o4
labels: []
created: 2026-12-18
closed: 2026-12-18
close_reason: "Merged as pull request 361."
---

## For you
When you unpark a project, from the window or with docket unpark, the coordinator gets a '[docket] unparked' notice and checks for stalled work, instead of staying idle until something else wakes it.
## Why now
The docket half of docket-8o4: unparking never wakes the coordinator. The skills half (sk-nz8, building) handles the notice by running go-state.
## Touches
parking::change reports whether Parked to Active actually changed; a new Wake::Unparked in docket-core question delivery, routed through Config::resolve and Wake::attempt; both the window's park_project and docket unpark --owner send it, best effort, only on Parked to Active.
## Leaves alone
Parking itself, other wake notices, and refresh_ready's rules.
## How to check
Park then unpark a project from the window and from docket unpark --owner: the coordinator's terminal receives '[docket] unparked' once each time; unparking an already active project sends nothing; with Herdr unavailable, unparking still works and sends nothing.
## Risk or cost
Small; a missed notice leaves today's behaviour.
## Visual change
No

## Notes
- 2026-12-18 docket: Backlog: Created without an approved epic
