---
id: docket-sux
title: "Pull requests screen shows project type and what a pull request still needs"
type: feature
status: closed
priority: 3
parent: docket-c9s
blocked_by: ["docket-bzn","docket-p9m.20"]
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-19
closed: 2026-12-21
close_reason: "Merged as pull request 500: pull request cards name the project type and what is still missing, per the owner pick Chips on the branch row; gate exit 0 at f4161942."
stage: "end"
---

## For you
The Pull requests screen shows each pull request's project type and, for personal and prototyping, what it still needs before it merges without your Approve (for example "waiting for review at this head", or "needs Approve: changes protected paths").

## Why now
Merge-types spec (skills sk-zss, decision 13): kept out of the spec as its own design ticket. Blocked by docket's typed verdict ticket.

## Touches
Pull request cards in the window.

## Leaves alone
The verdict; Approve.

## How to check
Settled by the design round: each card shows its type; a personal card lists what is missing, and the list empties as gate and review land; a production card looks as today.

## Risk or cost
Small; mockups first.

## Visual change
Yes

## Notes
- 2026-12-19 docket: Backlog: Created without an approved epic
- 2026-12-20 user: 2026-12-20 coordinator: design-round build t477 is idle on purpose: it waits for pull request 475 (docket-p9m.20), now in a conflict round, before starting implementation.
