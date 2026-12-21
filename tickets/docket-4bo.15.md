---
id: docket-4bo.15
title: "Remote slice 5: far ticket views, projects, pins and history per machine"
type: task
status: closed
priority: 2
parent: docket-4bo
blocked_by: ["docket-4bo.12"]
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-14
closed: 2026-12-15
close_reason: "Another machine's tickets can be read from the window: Board, List, Graph, Timeline, Backlog, reader and documents, per-machine pins, search and history, with source and age in the machine strip. Owner picked In the machine strip. Gate 0; no real second machine tried."
---

Slice 5 of docs/specs/remote.md and the report in builds/docket-4bo.9. Project switch and All projects on the far machine at both widths; Board, List, Graph, Timeline, Backlog, drawer and documents read from the far side; pins, search and Back/Forward history kept per machine. Acceptance: rendered tests at 658 and 1198; owner trial.

## For you
With another machine selected in the machine strip, you can read that machine's tickets: Board, List, Graph, Timeline and Backlog, a ticket reader with its documents, project switching and All projects, each with its own pins, search and history.

## Why now
You approved far pull requests (docket-4bo.12); tickets are the next thing you need to see on the other machine before far Go and limits (docket-4bo.16) make sense.

## Touches
- The far machine's screen: a Tickets tab beside Decisions, with the same ticket views as Local, read only
- The machine strip: which machine and project you are reading, "Read only" and how old the reading is, with Retry when a read fails
- Per-machine pins, search and Back/Forward history

## Leaves alone
- Local ticket views and every local action
- Any writing on the far machine: no Go, park, edit or close from here (that is docket-4bo.16)
- Far Decisions and pull requests

## How to check
Select the other machine, open Tickets, open a ticket and one of its documents, switch project and come back with Back. Stop the far machine's connection: the last rows stay, the age changes colour and Retry appears.

## Risk or cost
Reads go over the connection to the other machine and can be slow or fail; stale rows are shown with their age rather than hidden.

## Visual change
Yes
