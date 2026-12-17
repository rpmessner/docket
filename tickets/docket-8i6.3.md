---
id: docket-8i6.3
title: "Notices are never dropped"
type: task
status: closed
priority: 2
parent: docket-8i6
blocked_by: ["docket-8i6.2"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-16
closed: 2026-12-16
close_reason: "Merged as pull request 286 at 120a0245: notices no coordinator can receive are kept in the checkout's notice store, shown as waiting, survive restarts, are rechecked and delivered once; tests with fake Herdr cover offline restarts, stale subjects and uncertain sends."
---

## For you
When no coordinator can receive a notice, it waits and is delivered once to the next coordinator that comes up, and you can see it is waiting.

## Why now
Your round 2 answer (decision 18): with no automatic starts, a ready notice can today reach no one.

## Touches
Pending notices stored with the ticket records, surviving a window restart; delivered once by the routing of decision 10; deduplicated; an uncertain send is not retried to a fallback. The window shows an undelivered receipt using the existing notice receipt styling.

## Leaves alone
Routing rules themselves, and any new window layout.

## How to check
With every coordinator ended, a ready notice shows as undelivered, survives a window restart, and reaches the first coordinator started afterwards exactly once.

## Risk or cost
Replaying a stale notice could re-trigger work; delivery rechecks the ticket's current state before sending.

## Visual change
No

## Details
Spec: docs/specs/epic-coordinators.md (approved, docket-q-627a332bc926d3c7). Design pack: docs/specs/epic-coordinators.design.md. Breakdown: builds/docket-8i6/plan.md. Decision 18.

## Notes
- 2026-12-16 docket: Backlog: Deferred by request
