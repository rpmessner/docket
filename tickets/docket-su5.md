---
id: docket-su5
title: "Herdr look: Decisions tabs match the ticket tabs; coordinator button is clipped"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-jei"]
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-15
closed: 2026-12-15
close_reason: "Decisions tabs use the ticket tab style with counts in chips; the coordinator button never shrinks below its label and shortens only the project name. Owner picked Same tabs. Gate 0."
---

## For you
The Decisions tabs (Questions, Your steps, Pull requests, Work approvals, Answered) get the same tab style as Board, List, Graph, Timeline and Backlog, and the "Coordinator: docket" button in the bottom bar fits without its first letter being cut off.

## Why now
You reported both on 2026-12-15, right after the Herdr look was installed: "these tabs should change too, and the coordinator button doesn't fit". The look restyled the ticket tabs but left the Decisions tabs as pills, so the two halves of the window disagree, and the coordinator button is clipped at the left edge of the bottom bar ("oordinator: docket").

## Touches
- The Decisions tab row at both widths, including counts and the selected tab
- The bottom bar's coordinator button: position, padding and what happens when the name is long or the window is narrow

## Leaves alone
- What the tabs and the button do
- Tab order, counts and names
- Everything else in the bottom bar

## How to check
At 658 and 1198 the Decisions tabs look like the ticket tabs, with the selected one marked the same way. The coordinator button shows its whole label with normal padding; with a long project name it shortens the name, never the word.

## Risk or cost
Five tabs with counts are tight in the narrow pane; the new style must not make them wrap or clip.

## Visual change
Yes

## Notes
- 2026-12-15 docket: Backlog: Deferred by request
