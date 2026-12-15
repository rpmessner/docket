---
id: docket-m2k
title: "Approved work with an open pull request reads in_review, not unclaimed, in ready and capacity"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "Approved tickets with an open pull request and no build report pickup in_review, are left out of unclaimed and no longer take a build slot; ready, capacity and stalled agree. Gate 0."
---

## For you
Work that already has an open pull request stops looking like it needs a build: coordinators are not prompted to launch it and it does not show as waiting to start.

## Why now
Reported by the skills coordinator on 2026-12-14. For a coordinator's own change with no build terminal and an open pull request, `docket stalled --json` correctly says in_review, but `docket ready --go --json` gives pickup `unclaimed` and `docket capacity --json` lists the ticket under `next`. A coordinator reading only the queue would launch a second build for finished work.

## Touches
- `docket ready --go --json`: a ticket whose branch has an open pull request reads `in_review`
- `docket capacity --json`: such a ticket stays out of `next`
- The stop check and go-state scripts in skills read these; tell the skills coordinator the new value before it ships

## Leaves alone
- How a pull request is matched to a ticket (the branch name carries the ticket id)
- Tickets with a build terminal, which already read `building` or `turn_ended`

## How to check
In a scratch repo with a fake GitHub: an approved ticket with an open pull request on its branch reads `in_review` in `ready --go` and is absent from capacity `next`; closing or merging the pull request returns it to its normal state.

## Risk or cost
`ready --go` learns about pull requests, which needs the cached pull request list; with no cache or no network it must fall back to today's answer, never hide a ticket.

## Visual change
No

## Notes
- 2026-12-14 docket: Backlog: Deferred by request
