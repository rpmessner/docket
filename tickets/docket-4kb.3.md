---
id: docket-4kb.3
title: "Graph: redesign the control row at the top"
type: feature
status: closed
priority: 2
parent: docket-4kb
blocked_by: ["docket-4kb.1"]
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-15
closed: 2026-12-15
close_reason: "Pull request 239 merged into the integration branch at 7584215; combined gate on the identical tree e3dcc12 exited 0; installed and the window relaunched"
---

## For you

The row above the Graph (Epic map, back and forward arrows, the epic counter and name, zoom and fit) becomes a tidy toolbar using the control kit, and says only true things about where you are.

## Why now

On 2026-12-15 you wrote: "we have a lot of little visual issues … the board and timeline tabs could use a redesign; the list is ok, the graph could use a redesign for the controls at the top; the focus tickets button should be more like an icon that hides the sidebar; see what we can do to replace a lot of these large buttons w/ icon buttons or prettier controls; let's do another 'prettify' pass on the whole site".

## Touches

The Graph's top control row at both widths.

## Leaves alone

The graph itself: nodes, edges, layout, panning and zooming behaviour.

## How to check

The controls fit on one row at 658 without cutting the epic's name mid-word; each has a tooltip; the counter matches what the arrows can reach.

## Risk or cost

Depends on the control kit's pick. The counter's wrong total is fixed separately as a bug and must stay fixed here.

## Visual change

Yes

## Notes
- 2026-12-15 docket: Backlog: Created without an approved epic
