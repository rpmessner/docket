---
id: docket-8i6.2
title: "Notices go to the initiative's coordinator"
type: task
status: closed
priority: 2
parent: docket-8i6
blocked_by: ["docket-8i6.1"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-16
closed: 2026-12-16
close_reason: "Merged as pull request 281 at ce55984c; 12 scoped notice tests; unscoped repos unchanged; installed and relaunched here."
---

## For you
Each notice about a ticket reaches the coordinator of that ticket's initiative, so one initiative's reports no longer queue behind another's merges.

## Why now
The reason for the epic: today every notice for every epic reaches the one repo coordinator.

## Touches
Routing per the spec's table (decision 10): ready, needs your decision, answered fallback, step done and report reminders go to the initiative's coordinator, else repo, else global. Approved goes to the repo coordinator, and to the initiative only as information. Sent back goes to the initiative. Merged goes to the initiative and never to the coordinator that merged. A moved ticket's later notices follow the move; a running build stays with its coordinator (decision 11). An answer to a still-running asker goes straight to it, as today (decision 22).

## Leaves alone
Pending delivery when nobody is reachable (next ticket), the window, and the skills scripts.

## How to check
Fake-Herdr CLI tests: A's ready notice reaches only A; an unparented one only repo; with A ended, repo; after a move, B, while a build held by A stays with A; merged never reaches its merger; a running asker still gets its answer directly.

## Risk or cost
A routing gap sends work nowhere or twice; both are failures under the spec. Each row of the table has a test.

## Visual change
No

## Details
Spec: docs/specs/epic-coordinators.md (approved, docket-q-627a332bc926d3c7). Design pack: docs/specs/epic-coordinators.design.md. Breakdown: builds/docket-8i6/plan.md. Decisions 10, 11, 22; builder-check notes 'A move changes future work' and 'One actionable destination'.

## Notes
- 2026-12-16 docket: Backlog: Deferred by request
