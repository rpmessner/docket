---
id: docket-euh.8
title: "The standalone Questions view uses the one-button layout"
type: task
status: closed
priority: 2
parent: docket-euh
blocked_by: []
related: ["docket-euh.6"]
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-28
closed: 2026-12-28
close_reason: "Merged in #673: standalone Questions uses one filled button and ⋯"
---

## For you
The standalone Questions view (docket ui send questions) shows the same one filled button and ⋯ as the Review desk.

## Why now
docket-euh.6's last check found it still shows Accept, Send answer, Ask for more evidence and Not now as four worded keys, unlike every other place a question appears.

## Touches
- The standalone Questions view's question cards

## Leaves alone
- What each answer records
- The Review desk, which already changed in #668

## How to check
Run docket ui send questions. Each card shows one filled button (Accept, or Send answer once you type) and ⋯ with the other answers, matching the Review desk.

## Risk or cost
Small. One more view moves to the shared layout. You see pictures before it is built.

## Visual change
Yes

## Notes
- 2026-12-28 docket: Backlog: Deferred by request
