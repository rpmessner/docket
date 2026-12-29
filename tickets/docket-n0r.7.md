---
id: docket-n0r.7
title: "Stricter or looser rules for one ticket"
type: feature
status: closed
priority: 2
parent: docket-n0r
blocked_by: ["docket-n0r.5"]
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-25
closed: 2026-12-27
close_reason: "Merged in #632"
stage: "end"
---

## For you
You can give one ticket stricter or looser rules than its project, and the ticket shows the difference.

## Why now
Loosening a whole project to get past one ticket is how rules quietly wear away.

## Touches
- The ticket's page, with its own rules and who set them
- The answer docket gives for that ticket

## Leaves alone
- The project's settings
- The protections that are always on

## How to check
Loosen Approve for one ticket with a running build: only that ticket stops waiting. An agent can make a ticket stricter but is refused when loosening it.

## Risk or cost
A looser rule for one ticket applies at once, even to a build already running, as you accepted.

## Visual change
Yes

## Details
Decision 11.

- [ ] A looser exception is an owner record that agents cannot write
- [ ] States pictured: no difference, stricter, looser, both
- [ ] The merge answer names the exception as its reason

Spec: docket `docs/specs/project-settings.md`. Design pack: docket `docs/specs/project-settings.design.md`. Both approved in docket-q-b9f60f3566fe6a31; this breakdown in docket-q-8d5e012a7f6c8fcb.

## Notes
- 2026-12-25 docket: Backlog: Deferred by request
