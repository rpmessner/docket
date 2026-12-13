---
id: docket-dnc.5
title: "Graph data: graph --json with layout and routing in the core"
type: task
status: closed
priority: 2
parent: docket-dnc
blocked_by: ["docket-dnc.2"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "merged in PR #10: graph --json with layout in the core; gate passes; live Herdr states verified on the docket epic"
---

## What to build
`docket graph --json [<epic>]` (decisions 11, 12, 24): per epic, nodes with state (closed, building, ready, blocked), layer, row, unlock count and documents; edges with waypoints. Layout in the core with no layout library: longest-path layering, a virtual waypoint in every layer a long edge crosses, barycenter sweeps keeping the fewest crossings, per-gutter track ordering. Reference behaviour: mod/graph.py and the routing in mod/main.js. `building` comes from a live Herdr terminal labelled `ticket=<id>`, falling back to `in_progress` when hc is absent or stopped.

## Interfaces
Produces: the graph model the window draws.

## Acceptance
- [ ] Property tests: no edge crosses a card; all edges into one ticket share a track and no two bundles share one
- [ ] With Herdr stopped or hc off the path, every command works and `graph` reports `in_progress` tickets as building
- [ ] Output for the dotfiles and skills epics is reviewed against the interim view

Spec: docs/specs/docket.md (approved 2026-12-12). Design pack: docs/specs/docket.design.md.
