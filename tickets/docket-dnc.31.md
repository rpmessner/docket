---
id: docket-dnc.31
title: "Graph view: subtle 'humming factory' motion"
type: task
status: closed
priority: 2
parent: docket-dnc
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "Merged in pull request 56, approved from the window after the owner looked at the Graph."
---

## What to build
Ryan, 2026-12-13: "for visual flair, the graph view should have kind of a 'humming factory' vibe to it; don't overdo it, but some subtle hints in that direction might be good for now; I'd like to continue adding little bells and whistles like animations, but I'd like to keep them subtle for the time being, until we find something more involved is required".

Motion on the Graph that says work is flowing, driven only by real state, quiet enough to ignore.

## Acceptance
- [ ] Every moving thing maps to a real state: in progress, ready with a go mark, just closed. Nothing moves for decoration alone; a graph with no work in progress is still
- [ ] In-progress tickets have a slow, low-contrast sign of running; edges out of them show direction of flow
- [ ] A ticket that closes while the Graph is visible settles once, then is still
- [ ] Subtle: slow cycles, small changes in brightness or position, Theme colours only; readable as a still image
- [ ] Reduced motion (DOCKET_REDUCED_MOTION=1) shows the same states without movement
- [ ] No animation runs when the Graph is not showing or nothing is in progress; idle CPU is unchanged
- [ ] Ryan looks at the Graph with a build running and says it reads as a factory humming, not a screensaver
