---
id: docket-nwi.29
title: "Children of a closed parent drop out of the Go queue"
type: bug
status: closed
priority: 2
parent: docket-nwi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-20
closed: 2026-12-20
close_reason: "Merged as pull request 480."
stage: "end"
---

## For you
Approved work under a ticket that closes keeps its place in line instead of silently disappearing.

## Why now
2026-12-20: docket-xg4.37 closed when its pull request merged. Its two children, docket-xg4.37.1 and docket-xg4.37.2, had Go through it and picked designs, but dropped out of `docket ready --go` with no notice. Only the coordinator's stalled-Go hook noticed. The coordinator moved them under docket-xg4 by hand.

## Touches
How Go and queue eligibility are read for a ticket whose parent is closed: inherit from the nearest open ancestor, or keep the Go the closed parent gave.

## Leaves alone
Explicit Go on the ticket itself; Backlog and holds.

## How to check
A fixture with an epic → task (Go inherited) → closed task with two open children: both children stay in `docket ready --go` with their pickup. `docket check` warns about open children under a closed non-epic parent.

## Risk or cost
Small; one inheritance rule.

## Visual change
No
