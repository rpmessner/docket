---
id: docket-xg4.26
title: "Graph opens readable for large epics"
type: feature
status: closed
priority: 2
parent: docket-xg4
blocked_by: ["docket-xg4.1"]
related: []
supersedes: []
discovered_from: docket-xg4.18
labels: ["design"]
created: 2026-12-17
closed: 2026-12-20
close_reason: "Merged as pull request 444."
stage: "end"
---

## For you
Build the approved Graph spec (docs/specs/graph-fit.md on spec/docket-xg4.18-graph-fit, approved in docket-q-a1371a842c2d56dc): opening zoom never below a readable floor (about 65%, IDs at least 10px); a large epic opens at the floor panned to the nodes needing attention; Fit still fits everything; a two-row toolbar with the full epic title; ID-only nodes below the floor. Mockups first: the toolbar and opening view come to the owner as pictures.

## Why now
Spec docket-xg4.18 approved.

## Touches
Graph camera (opening zoom, pan), node content below the floor, the Graph toolbar.

## Leaves alone
Graph layout, the 25-300% zoom range, the pager, the split pane.

## How to check
The spec's acceptance checks: a large made-up epic at 658 and 1198 opens at or above the floor with attention nodes in view; Fit goes below and shows ID-only nodes; a small epic opens fitted; a 40-character title shows in full at 658.

## Risk or cost
Graph only.

## Visual change
Yes
