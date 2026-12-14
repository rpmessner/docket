---
id: docket-dnc.45
title: "No ticket may sit outside both Go and Backlog"
type: task
status: closed
priority: 2
parent: docket-dnc
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "Open tickets are always Go or Backlog: one decision table in core used by every write, new tickets without an approved epic land in Backlog, epic revocation parks unmarked children with rollback on failure, check warns and park-unmarked migrates, linked close keeps the mark until check --clean-closed in main, in-review wording for open blockers of closed work; gate exits 0 on 246bed9 plus the branch. Residual: owner revocation from a linked worktree command line"
---

## Why
Owner, 2026-12-14: "I still see tickets that are not marked go, and not in the backlog, this should not be possible". The spec allows a third state, Undecided (a ticket with no direct mark, no approved epic and not parked), and new tickets are born in it. Seen today: gw2-59c, gw2-ucw, gw2-y7x, we-qn3, and docket-d2i for a few minutes while its close on a build branch had cleared its Go mark before the closed ticket file reached the main checkout.

## What to decide and build
- Where a new ticket lands when it inherits no Go: Backlog by default, so Undecided cannot exist, or a forced choice at creation.
- Closing a ticket in a build worktree must not leave the main checkout showing it open without Go: either the mark outlives the branch-side close until the main checkout sees the closure, or the window treats a ticket closed on an open pull request branch as in review.
- Migration for tickets that are Undecided today in every configured repo.

## Acceptance
- [ ] No command or window action can produce an open ticket that is neither Go (direct or inherited) nor Backlog; a test tries each route
- [ ] `docket ready --unmarked` is empty in every configured repo after migration, or the command is removed
- [ ] Spec decision on Undecided is rewritten to match

## Notes
- 2026-12-14 user: Owner, 2026-12-14, looking at the Graph: docket-dnc.37.3 showed Ready with Go while every ticket depending on it was Done ("this graph state seems illegal"). Cause: tickets built on the integration branch were closed as their pull requests merged there, but the first ticket stayed open waiting for the integration pull request to main. Add to this ticket: check warns (or refuses) when a closed ticket has an open blocker, and the Graph shows such a blocker as in review, not Ready.
