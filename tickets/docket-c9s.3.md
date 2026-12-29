---
id: docket-c9s.3
title: "Work approvals shows how each ticket fits the larger picture"
type: feature
status: closed
priority: 2
parent: docket-c9s
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-20
closed: 2026-12-23
close_reason: "merged #546 as e2fc2a5b15f7ce78a08871cfe2bcb025098fe69d"
stage: "end"
---

## For you
When you decide on a ticket in Work approvals, the row tells you where it sits in the larger work, so you do not have to open the graph or the epic to judge it.

## Why now
Owner, 2026-12-20: under Work approvals he could use more information about how the work fits into the larger picture. Today a row shows the ticket id, title, age and its proposal answers; an epic also shows its open ticket count. Nothing on the row names the epic, its progress, or what the ticket blocks or waits on.

## Touches
The rows and proposal card in Work approvals (crates/docket-window/src/go/view.rs, go/new.rs).

## Leaves alone
The approve, keep and move actions, and the Approved section state words.

## How to check
A ticket under an epic shows the agreed context on its row at wide and narrow widths without overflow; a standalone ticket shows no empty placeholder.

## Risk or cost
Medium. Which context to show is an open owner decision, asked as a question on this ticket; after that he picks the look from captures. Do not build before both.

## Visual change
Yes

## Notes
- 2026-12-20 docket: Backlog: Deferred by request
- 2026-12-20 user: Owner answered docket-q-16ff43c35bd74285 on 2026-12-20: show all four on each ticket in Work approvals: the epic line (parent title, one-line goal, progress), dependencies (unblocks and waits on), queue effect (queue position and free slots) and origin (who raised it, from what, when). Four items on one row is an overflow risk; the captures must show wide and narrow widths.
