---
id: docket-gi0
title: "Factory view in Graph: builds sitting in their stages"
type: feature
status: closed
priority: 3
parent: docket-c9s
blocked_by: ["docket-elz"]
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-19
closed: 2026-12-23
close_reason: "merged #543 as 8d2a079b12d1a8b55f42e09d665472a0e90ea934"
stage: "end"
---

## For you
A factory view in Graph: the factory's stage graph (select, prepare, design, build, review, correct, try-it, publish, merge-approval, integrate, close-out) drawn as a flow, with each live build sitting in its current stage across projects, the gates where you approve marked, and off-graph moves shown. One look tells you where every build is and where work is piling up.

## Why now
Owner picked C, A first (docket-q-e59f2ec5fa9ea796): stages on graph nodes come first (docket-elz); this factory view gets its own design round after.

## Touches
A new Graph mode, the window's reading of the factory definition (skills factory/factory.yaml) and of every build's stage log.

## Leaves alone
The ticket graph and epic map; how stages are recorded; the factory definition.

## How to check
Settled by the design round. At minimum: every running build appears once, in the stage its log records; a stage move shows without a restart; gates are visibly distinct; a project not on the factory yet shows its builds as unstaged rather than hiding them.

## Risk or cost
Medium: a new view; needs mockups and a ux-critique pass.

## Visual change
Yes

## Notes
- 2026-12-19 docket: Backlog: Created without an approved epic
- 2026-12-21 user: 2026-12-21 coordinator t5cg, for docket-q-4681e37a19ca16d5: the build recommends Flow map if the key question is how work moves through the factory, and Stage board if scanning titles matters more. I recommended Stage board: the arrows add little once each stage lists where it can go next, and Flow map hides titles and puts the extra routes in one long line. builds/docket-gi0/report-r2.md.
