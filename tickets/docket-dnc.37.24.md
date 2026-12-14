---
id: docket-dnc.37.24
title: "Graph tab opens on the dependency graph, not the epic tile map"
type: task
status: closed
priority: 2
parent: docket-dnc.37
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-14
closed: 2026-12-14
close_reason: "Graph opens on a dependency graph (last viewed epic, else first unfinished, else first); reselecting Graph keeps it; Epic map then Escape restores it; Board keeps its map; rendered tests at 658 and 1198; gate exits 0 merged with 5cbda1c"
---

## Why
Owner, 2026-12-14: opening Graph showed tiles ("just the board all over again") and he could not find the graph. Since docket-dnc.37.8 the Graph tab opens on the epic map in any repo with three or more epics; the dependency graph is one click away behind a tile, and nothing on the map says so.

## What to build
Graph opens straight on a dependency graph: the epic last viewed in that repo, otherwise the first active epic. The epic map stays reachable from the Epic map button. Reselecting the Graph tab must not throw the owner back to tiles. Decide with the owner whether the Board keeps opening on its map (docket-dnc.37.10).

## Acceptance
- [ ] In a repo with three or more epics, clicking Graph shows nodes and edges without a further click
- [ ] The epic map is still one click away and returning from it restores the graph that was showing
- [ ] Spec decisions 40, 41 and 46 are updated to match

## Notes
- 2026-12-14 user: Owner, 2026-12-14: "back and forward do not work the way you would expect". The arrow buttons beside Epic map in a focused graph look like browser back and forward but step to the previous and next epic (Epic 3/5). Expected: back returns to where he just was (the map, or the previous graph), forward redoes it. Stepping between epics needs a different control or label. Confirm with the owner which arrows he meant if the window also has history keys.
- 2026-12-14 user: Correction, owner 2026-12-14: he meant the mouse back and forward buttons, not the arrow buttons. That is filed separately as a history bug. The arrow buttons stepping between epics remain as they are unless he says otherwise.
