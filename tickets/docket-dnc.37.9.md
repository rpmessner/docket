---
id: docket-dnc.37.9
title: "Epic map: cross-epic blockers named and linked"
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
close_reason: "Epic map names outside blockers, links to them and returns; gate ok at c6b56b3 plus change"
---

## What to build
Slice 2 of concept C. Today the Graph cannot show a blocker in another epic.

## Acceptance
- [ ] A tile whose work is blocked by another epic says so by name (Needs <epic>), linking to that epic's tile or focus
- [ ] With several outside blockers a tile shows the first unresolved one and a count that opens the full list (no duplicated tiles)
- [ ] In focus, an epic's outside blocker appears above its local chain
- [ ] Following a link and coming back returns to the same tile and filter
