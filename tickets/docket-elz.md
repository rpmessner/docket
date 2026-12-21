---
id: docket-elz
title: "Graph nodes show a building ticket's factory stage"
type: feature
status: closed
priority: 2
parent: docket-c9s
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-19
closed: 2026-12-20
close_reason: "Merged as pull request 457."
stage: "end"
---

## For you
On the ticket graph (and the epic map's building counts), each building ticket shows its current factory stage, such as "review", "correct" or "try-it", instead of just Building, read from its build's stage log. A ticket whose last move was off the factory's graph is marked so you can see it.

## Why now
Owner, 2026-12-19: "we should also update our graph view to comport more with ofs builds"; picked C, A first (docket-q-e59f2ec5fa9ea796). Skills builds now write a stage log (sk-xr6.2, sk-xr6.4), and docket-core already reads it (loop_record.rs), but no view shows it. The factory view (B) is docket-elz's follow-up ticket.

## Touches
Graph nodes for building tickets, the window's reading of each build's loop record, and its refresh when the log changes.

## Leaves alone
How stages are recorded; Board, List and Timeline; the factory view (separate ticket).

## How to check
With a build mid-review, its node shows "review"; when the coordinator logs the move to try-it, the node shows "try-it" without restarting the window. A build with an off-graph last move shows the mark. A ticket with no stage log still shows Building. Window tests cover the three cases.

## Risk or cost
Small to medium: a visual change on graph nodes; the design round picks how the stage label sits on the node.

## Visual change
Yes
