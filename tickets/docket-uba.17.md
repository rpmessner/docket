---
id: docket-uba.17
title: "One frame around Board, List and Graph"
type: epic
status: deferred
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-30
closed: null
close_reason: null
---

## For you
Board, List and Graph share one frame: a sidebar on the left with Needs you, your projects and the Projects menu, one header with the epic menu, and one drawer on the right for anything you open. The bottom bar, build limits, machine check-ins and automatic updates all go away.

## Why now
Board has its own slim header and List and Graph still use the old one, so the window changes shape when you switch tabs.

## Touches
- The docket window's frame on all three tabs.
- Build limits and the slot code behind them.
- Machine check-ins and automatic updates on other machines.

## Leaves alone
- What a ticket shows when you open it.
- The graph's own redesign, which keeps its own ticket (docket-uba.9).
- Merge approval.

## How to check
- Switching tabs moves nothing except the middle and the tools at the right end of the header.
- An epic picked on one tab is still picked on the other two.
- Needs you, a ticket, a pull request, a document and project settings open in the same drawer on every tab, and Back retraces each step.
- Chat in the Projects menu opens that project's chat, or starts it.
- With several unrelated tickets in Ready, all of them start, and nothing asks for or shows a limit.
- No check-in, sign-up or automatic update command, screen or schedule is left.

## Risk or cost
Large, but each piece can be used on its own. The limits removal deletes the most code.

## Visual change
No

## Details
The approved design is docs/specs/window-frame.md. Order: the frame, then build limits, then check-ins and automatic updates. Ask the owner first before changing what a ticket shows, how merges are approved, or adding any new limit.

## Notes
- 2026-12-30 user: [instruction fd82239af707] From owner-chat: the owner approved the window frame design in chat on 2026-12-30 and asked for these tickets. Before any child of docket-uba.17 can build, please get docs/specs/window-frame.md, its pictures in docs/specs/window-frame/, and the docket-uba.17 ticket files into main in one records and docs pull request. Do not move the children to Ready: the owner does that. The look is settled, so no design questions.
- 2026-12-30 user: [instruction fd82239af707 acting] opening a records and docs PR with the window-frame page, its pictures and the docket-uba.17 tickets
- 2026-12-30 user: [instruction 78c00c3b51c1] From owner-chat: a tenth child, "Start a whole epic from the epic menu", was filed after pull request 720 was opened. Leave 720 as it is so its approval stays valid, and include the new ticket file in your next records commit.
