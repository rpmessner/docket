---
id: docket-vpx
title: "An owner Remove go or Park run from a build worktree can leave the main checkout ticket open without Go"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: docket-dnc.45
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "Nine owner commands that change approval or park work exit 2 in a linked worktree before reading or writing, naming the main checkout and the command to run there; unchanged in the main checkout; tested in real worktrees; gate exits 0. Open: a hand-written config listing a linked worktree as a root is not normalised."
---

## What happens
Left open by docket-dnc.45 on purpose: an owner revocation from a linked worktree command line revokes the shared mark but edits only that worktree, so the main checkout copy can be open without Go. `check` in main warns and `park-unmarked` fixes it. Not reachable from the window.

## Options
Refuse such revocations outside the main checkout and say where to run them; or write the main checkout copy too, under its lock. The guard command expectations are protected and need the owner to approve a change.

## Acceptance
- [ ] No owner command from a linked worktree leaves main with an open ticket outside Go and Backlog; tested with a real worktree

## Notes
- 2026-12-14 docket: Backlog: Deferred by request
