---
id: docket-qug
title: "Reorder PR 367 pictures so all required captures fit the viewer"
type: chore
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-2ht.7"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-18
closed: 2026-12-18
close_reason: "Done by the coordinator: moved the six not-pictured captures below the Evidence table in pull request 367's body and in builds/docket-2ht.7/pr.md; head c2c6a24e unchanged; check-body complete."
kind: break_fix
---

## For you
Reorder the body of pull request 367 (docket-2ht.7) so that you can approve it. Today the six "not pictured" captures come before the before/after table. That pushes pictures 17-20 (before and after for waiting-hook-1198-dark and waiting-reconnect-658-dark) outside the window's 16-picture viewer, so the card says "Design evidence could not be verified" and disables Approve and Send back. Put the 14 required before/after pictures within the first 16, for example by moving the not-pictured section below the table or linking those six instead of embedding them. Do the same in builds/docket-2ht.7/pr.md. Leave the head commit c2c6a24e unchanged.

## How to check
On the Pull requests screen, #367 shows all 7 changes passing with Before and After ticked, and "Approve on Local" is enabled. `docket pull check-body` still reports complete.

## Visual change
No

## Notes
- Owner request in issue chat for docket-2ht.7, 2026-12-18: "yes file tickets so we can update the PR so we can approve and so that this is less likely to happen in future"
- 2026-12-18 docket: Backlog: Created without an approved epic
