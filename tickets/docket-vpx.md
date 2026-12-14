---
id: docket-vpx
title: "An owner Remove go or Park run from a build worktree can leave the main checkout ticket open without Go"
type: bug
status: deferred
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: docket-dnc.45
labels: []
created: 2026-12-14
closed: null
close_reason: null
---

## What happens
Left open by docket-dnc.45 on purpose: an owner revocation from a linked worktree command line revokes the shared mark but edits only that worktree, so the main checkout copy can be open without Go. `check` in main warns and `park-unmarked` fixes it. Not reachable from the window.

## Options
Refuse such revocations outside the main checkout and say where to run them; or write the main checkout copy too, under its lock. The guard command expectations are protected and need the owner to approve a change.

## Acceptance
- [ ] No owner command from a linked worktree leaves main with an open ticket outside Go and Backlog; tested with a real worktree

## Notes
- 2026-12-14 docket: Backlog: Deferred by request
