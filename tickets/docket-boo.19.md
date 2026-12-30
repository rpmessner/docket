---
id: docket-boo.19
title: "Confirm appears where Close epic was"
type: bug
status: closed
priority: 2
parent: docket-boo
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-29
closed: 2026-12-29
close_reason: "Merged in #685: Confirm appears where Close epic was"
---

## For you
When you click Close epic, Confirm appears in the same spot, at the right of the row. Cancel sits to its left, and the question takes the place of "Finished · 8 closed".

## How to check
1. On Home, under Finished, click Close epic on an epic whose tickets are all closed.
2. Confirm is on the right, where Close epic was, with the same right edge and the same vertical position. Cancel is just left of it.
3. In a window wide enough for the question and both buttons on one line, the row keeps its height and the rows below do not move.
4. Click Cancel: Close epic is back in the same spot.
5. In a narrow window the question wraps on the left, and the buttons stay on the right.
6. The keyboard still works: Tab reaches both buttons.

## Visual change
Specified
> the action button moves w/ the confirm, it should be in the same space

## Details
`finished_controls` in `crates/docket-window/src/backlog.rs`. At rest it is one line: the count on the left and Close epic on the right. In `State::Confirming` it becomes a column: the question, then Confirm and Cancel below it on the left.

Use the resting line for both states: text on the left, which can shrink and wrap, and buttons on the right in the order Cancel, Confirm. The words and the confirmation step stay the same. `epic_confirmation` uses the same function for epics closed from a menu, so check that it still fits there and in the compact map tile.

The owner sent two screenshots of their own window. They are not attached because this repository is public; take any pictures from a scratch window with made-up data.

- [ ] A window test checks that the right edge and top of Confirm match those of Close epic

## Notes
