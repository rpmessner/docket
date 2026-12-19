---
id: docket-f9v
title: "docket check reports a coordinator's own close-out as claimed, nothing running"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-18
closed: 2026-12-18
close_reason: "Merged as pull request 374."
---

## For you
When a coordinator does a close-out itself (for example a fix for a sent-back pull request, with no build terminal), docket check reports the ticket as 'claimed, nothing running', the same wording as a stale claim. It reads as something stuck, and may turn on the project's needs-you mark while the coordinator is working.
## Why now
Seen on another machine's project, raised by its coordinator.
## Touches
docket check's stale claim rule, and whatever feeds the project's needs-you mark from it: a claim held by a live coordinator working the ticket (its open pull request, or a coordinator hold or mark) is not stale.
## Leaves alone
A real stale claim: in progress with no build, no open pull request and no live coordinator activity.
## How to check
In a scratch repo: an in-progress ticket with an open pull request and a live coordinator, no build terminal, is not reported as claimed, nothing running and raises no needs-you mark; the same ticket with no pull request and no coordinator still is.
## Risk or cost
Small; must not hide real stale claims.
## Visual change
No

## Notes
- 2026-12-18 docket: Backlog: Created without an approved epic
