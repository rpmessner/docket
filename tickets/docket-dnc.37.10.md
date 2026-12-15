---
id: docket-dnc.37.10
title: "Epic map on the Board: lane summaries per epic"
type: task
status: closed
priority: 2
parent: docket-dnc.37
blocked_by: ["docket-dnc.37.8"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-14
close_reason: "Board epic map on the shared Map and Focus table; rendered tests at 658 and 1198; gate exits 0 merged with 2da1015; captures on pr-assets 79813c4"
---

## What to build
Slice 3 of concept C. The Board offers the same map: each epic tile shows its lane counts (blocked, ready, building, done); focusing a tile shows that epic's board rows at full pane width.

## Acceptance
- [ ] The Board at 20 epics no longer needs scrolling past every epic to find active work
- [ ] Board filters (Blocked only, Show Done) and the List links from capped cells keep working inside focus
- [ ] Switching Graph and Board inside a focused epic keeps the focus
