---
id: docket-nwi.70
title: "Read a ticket's live slot grant without side effects"
type: task
status: closed
priority: 2
parent: docket-nwi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-27
closed: 2026-12-30
close_reason: "Dropped by the owner, not delivered"
stage: "build"
---

## For you
Scripts can ask docket whether a ticket already holds a live slot grant, without that question itself issuing, ranking or releasing anything. Grant notices (sk-xr6.121) can then record a launch that fails before the launcher's capacity read.

## Why now
Skills asked (t82n, for sk-xr6.121): `docket capacity --json` ranks, issues grants and lifts a lapse pause, and `docket capacity report` only shows history. So no read is free of side effects. sk-xr6.121 ships without it and records the gap.

## Touches
A read-only `docket slot show <ticket> [--job J] --json`. It returns each live grant for the ticket with grant id, job, granted_at and expiry, or an empty list. It reads the slot journal under the existing lock and writes nothing. Add it to the consumer contract (fields and an empty result that isn't an error).

## Leaves alone
Ranking, grant issuing, lapse pauses, redeem and release, and `capacity` output.

## How to check
A test shows `slot show` returns the live grant's id, job and expiry, and an empty list after expiry or redemption. Its journal and lock file bytes are identical before and after. verify-slots still passes.

## Risk or cost
Low: a new read-only command.

## Visual change
No

## Notes
- 2026-12-27 docket: Backlog: Deferred by request
- 2026-12-27 user: Parked for the sk-biw trial at 213f26aaf05f30a9d53398d68ffb11ec813685fe on feat/docket-nwi.70-slot-show (worktree kept; final gate not run; lint fix included).
