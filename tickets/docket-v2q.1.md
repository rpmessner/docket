---
id: docket-v2q.1
title: "Far Board with few or no epics still shows the old far screen"
type: bug
status: closed
priority: 2
parent: docket-v2q
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-17
closed: 2026-12-17
close_reason: "Merged as pull request 300 after the owner's Approve; installed and relaunched on the desktop at 4f201419."
---

## For you
A far project with fewer than three epics (or none) shows the same Board as Local, not the old far screen with a search box, "Done 0 / Blocked only / Show Done" and "No tickets on this board on work_mac".

## Why now
Found during the docket-vbl design round after docket-21m merged: `machines/view/tickets/board.rs` `epic_board` returns None unless a project has at least three identified epic tiles, so `machines/view/tickets.rs` falls through to the pre-21m results, filters and empty state.

## Touches
The far Board path in machines/view/tickets (and tickets/board.rs): use the shared overview for any number of epics, including none, as Local does.

## Leaves alone
Local; far List, Graph, Timeline and Backlog; the far snapshot.

## How to check
With made-up far projects holding 0, 1 and 2 epics, capture the far Board beside Local at 658 and 1198: same layout, counts and empty state.

## Risk or cost
Small; the old path may still be used elsewhere, so delete only what nothing else calls.

## Visual change
Specified
> I've connected, but the layout is much different than on the local tab, i'd rather it look the same
