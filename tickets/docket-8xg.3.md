---
id: docket-8xg.3
title: "The Triage page"
type: feature
status: closed
priority: 2
parent: docket-8xg
blocked_by: ["docket-8xg.2","docket-boo.3"]
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-26
closed: 2026-12-28
close_reason: "Merged in #671: the Triage page"
---

## For you
Three columns: First, In turn and Paused. Each First card shows the top two things holding it up. Select a card to see what it waits for and what it holds up.

## Why now
This is the page that answers "what's blocking the things I want done first".

## Touches
- A new Triage tab beside Timeline, so you can try it

## Leaves alone
- Timeline, which stays until the last step
- Home and Graph
- How the order and pauses work

## How to check
Open Triage. For each first choice you can say what it waits for and whether that is you. Pause something it needs: you are warned first, and the choice then says "You paused this".

## Risk or cost
Medium. You pick from pictures before it is built. Mockup: ~/.cache/owner-chat/triage-mockups/index.html

## Visual change
Yes

## Details
Decisions 12, 14 to 20 and 21. Dragging and opening an epic come next.

**Consumes:** the pause record, the First list and the real cause of each block.

- [ ] Every action works by button and by keyboard, with Undo
- [ ] Reasons agree with Home for the same ticket
- [ ] Every message in the spec's "What the page says" table
- [ ] Pictures at large, normal and narrow sizes, dark and light
- [ ] The count beside each reason has a tooltip saying what it is
- [ ] Check 5, and check 7: no slower than the Board with 150 open tickets

Spec: `docs/specs/triage.md`. Design pack: `docs/specs/triage.design.md`. Both approved in docket-q-31b764eee673995b; this breakdown in docket-q-5d97aacdb7750363. Layout B, three columns, picked in docket-q-db5bb66eb61e8e7a.

## Notes
- 2026-12-26 docket: Backlog: Deferred by request
