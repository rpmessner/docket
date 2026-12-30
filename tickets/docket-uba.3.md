---
id: docket-uba.3
title: "Starts and waits move cards on the board"
type: feature
status: closed
priority: 2
parent: docket-uba
blocked_by: ["docket-uba.1"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-29
closed: 2026-12-29
close_reason: "Merged in #697"
---

## For you
Starting, waiting, retrying and handing off a build move its card on the board, whether foreman or a coordinator runs it.

## Why now
Step 3 of docs/specs/flow.md, accepted by the owner in docket-q-0e0e562ab463831b.

## Touches
- Pickup from Ready, moves to Blocked with the real reason, failed launches, and the handoff to Review
- The foreman connection and the coordinator commands that report these events

## Leaves alone
- Slot limits, the guaranteed project slot and collision checks

## How to check
Schedule a ticket into Ready, then let it start, wait on a question, get the answer and hand off. The card moves Ready, In progress, Blocked, In progress, Review, and a repeated event never moves it twice or starts a second run.

## Risk or cost
Medium: this is the start path for every build.

## Visual change
No

## Notes
- 2026-12-29 docket: Backlog: Deferred by request
