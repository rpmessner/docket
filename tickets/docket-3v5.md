---
id: docket-3v5
title: "List: the approval note overlaps the next row"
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
close_reason: "Pull request 220 merged: List rows no longer overlap; approved sign beside the state; permanent overlap tests at three widths. Gate 0 with 221."
---

## For you
In the List view, rows for approved tickets stop overlapping: the "Approved" or "Approved via …" note no longer spills over the next row's title.

## Why now
You reported it on 2026-12-15 with a screenshot: "this page doesn't format correctly, the list view on the left". Every row is a fixed 44 px tall, sized for two lines (title, then id and epic). An approved ticket adds a third line, the approval note, which does not fit and is drawn on top of the row below. It shows now because the Mac epic has many tickets approved through their epic. The fixed height came in with the new look (pull request 182); the note is older.

## Touches
- The List row for a ticket that is approved directly or through its epic, at both widths
- Where the approval note sits so the row stays one height

## Leaves alone
- Row height for other tickets, sorting, filters and what a click does
- The wording of the note
- The same note in the ticket reader and on the other machine's list

## How to check
With the Mac epic's tickets in List at 658 and 1198: no text overlaps, every row is the same height, each approved ticket still says how it was approved, and long titles shorten instead of wrapping.

## Risk or cost
Small. The second line gets more crowded on narrow rows; the epic name shortens first.

## Visual change
Yes

## Notes
- 2026-12-15 docket: Backlog: Deferred by request
