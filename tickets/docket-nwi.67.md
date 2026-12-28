---
id: docket-nwi.67
title: "Record grant notice delivery and response in the slot history"
type: feature
status: closed
priority: 2
parent: docket-nwi
blocked_by: []
related: []
supersedes: []
discovered_from: docket-nwi.66
labels: []
created: 2026-12-27
closed: 2026-12-27
close_reason: "Merged in #649"
stage: "end"
---

## For you
When a slot grant goes unused, the history shows whether its notice reached the coordinator and what happened next.

## Why now
docket-nwi.66 found no delivery record for any of the 22 grants that lapsed in the first week, so 13 have no known cause. Skills filed sk-xr6.121 to send those records; docket must store them.

## Touches
- A docket slot verb (for example `docket slot notice <grant-id> --result delivered|refused|failed`) that appends a grant-linked event to the slot history.
- The capacity report can show them per grant.

## Leaves alone
- Grant expiry and ranking.

## How to check
A fixture where a grant's notice is delivered, read and redeemed, and one where it is delivered but never read: the history and report tell them apart.

## Risk or cost
Small; it only adds events.

## Visual change
No

## Notes
- 2026-12-27 docket: Backlog: Deferred by request
