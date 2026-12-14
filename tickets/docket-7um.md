---
id: docket-7um
title: "Mouse back and forward miss some navigation: history should work like a browser"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: ["docket-dnc.37.24"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "Mouse and keyboard history record every change of place (map and graph, All projects, filters, blockers, step previews) and restore scroll, zoom and filters per visit; side buttons handled at window level including over the picker; integrated with Graph-first; 26 focused rendered tests; gate exits 0 merged with 19df481. Real side buttons on the owner desktop not exercised by the build"
---

## What happens
Owner, 2026-12-14: with the mouse back and forward buttons, only some navigation changes register. He expects browser behaviour: every place he goes is a step, back returns to exactly the previous place, forward redoes it.

Seen while moving around the Graph: opening an epic graph from the epic map, and being sent back to the map by reselecting the Graph tab. Which changes are recorded and which are not is not yet established: the window reports `history_length` and `history_position` in `ui state`.

## What to do
Reproduce first in a scratch window with real mouse back and forward: list every navigation (ticket tab, decision tab, project, epic map filter, opening and leaving an epic graph, stepping epics, opening a ticket or question, drawer documents) and whether it adds a history step. Then make the set consistent.

## Acceptance
- [ ] A table of navigation kinds and whether each is a history step, before and after
- [ ] Opening an epic graph from the map and returning to the map are steps: back from a graph shows the map as it was, forward shows the graph again
- [ ] Rendered tests drive mouse back and forward across at least: tab change, project change, map to graph, graph to ticket
