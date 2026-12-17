---
id: docket-8i6.1
title: "Scoped coordinators and queues"
type: task
status: closed
priority: 2
parent: docket-8i6
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-16
closed: 2026-12-16
close_reason: "Merged as pull request 276 at cd2a0e8; unscoped ready and stalled output byte-identical; installed and relaunched here."
---

## For you
A coordinator can be started for one initiative (a top-level epic), and docket knows which coordinator covers which work. Nothing routes yet; this is the identity and queue layer the rest builds on.

## Why now
First slice of one coordinator per initiative; every other docket and skills ticket reads scope from here.

## Touches
Coordinator identity: a scope=<epic id> label beside role=coordinator; a missing scope means the repo coordinator (decision 9). Conflict is per scope. Top-level epic resolution through parents, from one snapshot. docket ready --go and docket stalled gain --scope <epic> and --scope repo (decision 12).

## Leaves alone
Notice routing, the window, the launcher and the merge guard. Unscoped output of ready --go and stalled stays byte-identical. Capacity is still counted per repo and globally, never per scope.

## How to check
With a fake Herdr holding a repo coordinator and two scoped ones: ready --go --scope A lists only A's approved work, --scope repo lists the rest, unscoped output matches today's byte for byte; two coordinators labelled for one scope show a conflict for that scope only.

## Risk or cost
Every coordinator lookup goes through this; a wrong default would hide the repo coordinator. Tests pin the missing-scope and malformed-scope cases.

## Visual change
No

## Details
Spec: docs/specs/epic-coordinators.md (approved, docket-q-627a332bc926d3c7). Design pack: docs/specs/epic-coordinators.design.md. Breakdown: builds/docket-8i6/plan.md. Decisions 1, 2, 9, 12; builder-check notes 'Scope is part of identity' and 'Partition work, not capacity'.

## Notes
- 2026-12-16 docket: Backlog: Deferred by request
