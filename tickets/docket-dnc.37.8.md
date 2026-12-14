---
id: docket-dnc.37.8
title: "Epic map: a Graph overview of epic tiles with state filters and focus"
type: task
status: closed
priority: 2
parent: docket-dnc.37
blocked_by: ["docket-dnc.37.3","docket-dnc.37.7"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-14
close_reason: "Graph opens on an epic map with groups, filters, focus and return; restores map or focus across tab changes; three rounds; gate exit 0 on the merged branch"
---

## What to build
Slice 1 of concept C, Map (chosen in docket-q-e3f31238784e0029). The Graph opens on a map of epic tiles grouped Active, Cross-blocked, Idle, Finished; a tile shows name, progress, ready and go counts; filters All, Active, Cross-blocked, Idle, Finished; clicking a tile focuses that epic's graph at full pane width; an Epic map control returns.

## Acceptance
- [ ] A repo with 20 epics shows every epic on the map without overlapping text; finished epics compress to a name and a total
- [ ] Ready and go counts are on every tile, and a repo-wide ready/unmarked count with Mark N go sits above the map (docket-dnc.37.7's control)
- [ ] Focus and return keep the map's filter and scroll position
- [ ] Fits the Split desk ticket pane's width, and the narrow single-pane mode
- [ ] The subtle factory motion stays, limited to active epics at map level
- [ ] A repo with one or two epics is not made worse: say what it shows
