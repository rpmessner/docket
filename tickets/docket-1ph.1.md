---
id: docket-1ph.1
title: "An unreadable step record should mark only its step, not fail Your steps"
type: bug
status: closed
priority: 2
parent: docket-1ph
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-20
closed: 2026-12-20
close_reason: "Merged as pull request 468."
stage: "end"
---

## For you
If a step record was written by a newer docket (or is damaged), Your steps still loads: the other steps show normally and that one says it can't be read, with a hint to update docket.

## Why now
docket-yz6 made unreadable holds and questions mark only their own record. Steps were left out of its pictured scope, so one bad step record can still fail the whole list.

## Touches
How the window and CLI read step records under .git/docket, and Your steps' presentation of an unreadable one (same warning style as yz6).

## Leaves alone
Go marks, approvals and merge receipts: those stay fail-closed. Records are never rewritten.

## How to check
In a scratch repo, a step file with an unknown field: Your steps loads, other steps show, that one shows as unreadable with the update hint, and done or cannot-do can't be recorded on it.

## Risk or cost
Small; follows yz6's pattern.

## Visual change
Yes

## Notes
