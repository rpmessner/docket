---
id: docket-4kb.25
title: "Timeline in the wide window: Tab does not reach a row's actions"
type: bug
status: closed
priority: 2
parent: docket-4kb
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-15
closed: 2026-12-16
close_reason: "Merged as pull request 253 at 3467222; combined gate with 254 exited 0; Tab reaches Timeline row actions at 1198 and 658."
---

## For you

In the wide window, pressing Tab on the Timeline reaches a row and shows its three actions (Still wanted, Move to Backlog, Close as stale), as it does in the narrow window and as it does with the pointer.

## Why now

Found on 2026-12-15 by the hover fix build (docket-4kb.24) while measuring rows: when the Timeline is opened fresh in the wide layout, its keyboard focus is not set up (the split divider takes the fallback focus first, `prepare_divider`; `triage.focus` is never initialised), so Tab does not reveal the row actions merged in pull request 247. With the pointer they work.

## Touches

Focus set-up for the Timeline in the split layout.

## Leaves alone

The row actions themselves and the divider.

## How to check

A window test at 1198 that opens the Timeline first thing, presses Tab and reaches the first row with its actions visible, then each action in order; the same at 658 still passes; dragging the divider by keyboard still works.

## Risk or cost

Small.

## Visual change

No

## Notes
- 2026-12-15 docket: Backlog: Deferred by request
