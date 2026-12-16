---
id: docket-dgp
title: "Merged notice still reaches the coordinator that merged, when it closes out quickly"
type: bug
status: in_progress
priority: 4
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-16
closed: null
close_reason: null
---

## For you

Stop the "is merged" line reaching the coordinator that did the merge. Pull request 258 suppresses it only while that coordinator still holds the ticket on the pull request; closing out releases the hold within seconds, so the line arrived anyway for 260 and 261 on 2026-12-16. Cost today: one wasted wake-up per merge.

## How to check

A window test: the coordinator holds a ticket on a pull request, the pull request merges, the hold is released before the window sees the merge; no merged line is sent to that coordinator. A merge of a pull request nobody held still notifies.

## Visual change

No

## Notes
- 2026-12-16 docket: Backlog: Deferred by request
