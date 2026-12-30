---
id: docket-uba.1
title: "Save one column per ticket"
type: feature
status: closed
priority: 2
parent: docket-uba
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-29
closed: 2026-12-29
close_reason: "Merged in #693: one saved column per ticket, with docket column preview"
---

## For you
Every ticket has one saved column (Backlog, Ready, In progress, Review, Blocked or Done), and every docket view and command gives the same answer.

## Why now
Step 1 of docs/specs/flow.md, accepted by the owner in docket-q-0e0e562ab463831b.

## Touches
- The saved ticket state and the allowed moves between columns, each recording its cause and actor
- A preview that maps every existing ticket from today's status, Go, pause and hold to a column

## Leaves alone
- Screens, the build start path and close-out (later tickets)
- Removing Go, pause, hold and First (the last ticket)

## How to check
Run the preview on this repository: every open and closed ticket gets exactly one column, and the uncertain cases are listed for the owner. Tests cover each allowed move and refuse the others.

## Risk or cost
Medium: every reader depends on it. The old fields stay until the last ticket.

## Visual change
No

## Notes
- 2026-12-29 docket: Backlog: Deferred by request
