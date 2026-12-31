---
id: docket-uba.17.1
title: "One header on Board, List and Graph"
type: feature
status: closed
priority: 2
parent: docket-uba.17
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-30
closed: 2026-12-31
close_reason: "Merged to main in PR #722; the run had stopped after the merge"
---

## For you
Board, List and Graph have the same header: the three tabs on the left, and tools only one tab needs on the right.

## Why now
Board has its own slim header and List and Graph still use the old one, so the window changes shape when you switch tabs.

## Touches
- One header used by all three tabs. It replaces Board's own bar, and on List and Graph the project tab row and the boxed tabs under it.
- Right end: search and status on List, zoom on Graph, nothing extra on Board.
- The update pill and the other notices Board's bar shows today stay in the header on every tab.
- Until the sidebar lands, the project button and Needs you stay in this header on every tab, so nothing is lost in between.

## Leaves alone
- The epic controls on each tab, the bottom bar, and the contents of the board, list and graph.

## How to check
- Switch between the three tabs at 1642 x 685 and 760 x 720. The tabs do not move and the header keeps its height.
- Search, status and zoom work as before from their new place, by mouse and keyboard.
- Projects and Needs you can be reached from every tab.
- At 760 wide, nothing in the header overlaps or is cut off.

## Risk or cost
Medium. It changes the top of the window everywhere, so tests that click the old tab rows need updating.

## Visual change
Specified
> a way to unify the design of the header between board/list/graph, also redesign the epic filter and carry that through to the other tabs; make the 'need you' header w/ all the project tabs a sidebar & pu tthe projetcts menu on the bottom of that

## Details
Design: docs/specs/window-frame.md. The owner picked this layout from three clickable mockups and approved the final mockup in chat on 2026-12-30, so do not file a design question.
Pictures: board-epic-menu.png, list-drawer.png and graph-ticket.png in docs/specs/window-frame.
