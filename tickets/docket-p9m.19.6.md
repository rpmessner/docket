---
id: docket-p9m.19.6
title: "Collisions: record capacity snapshots so idle slots with waiting work can be measured"
type: task
status: closed
priority: 3
parent: docket-p9m.19
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-20
closed: 2026-12-21
close_reason: "PR #489 approved and merged at ee9052dd; installed (receipt generation 64 at 87e8c8a9); gate passed"
stage: "end"
---

## For you
The collision report can say how often a slot sat idle while other approved work waited, and what collision checks would have changed about that.

## Why now
docket-p9m.19.4's score-only week can't measure idle capacity with other eligible work: the wait history doesn't record it (builds/docket-p9m.19.4/report.md).

## Touches
A versioned per-read snapshot in docket's wait history: free slots before and after ranking, actual grants and occupants, every otherwise eligible candidate not granted (project, target, score, rank and guarantee inputs, exclusion reason), and timestamps; plus the counterfactual rank with collision blocks for score-only periods. Bound the journal's growth and replay cost.

## Leaves alone
Grants, rank and merge policy.

## How to check
A fixture history with an idle slot and a waiting eligible candidate reports that idle time, and the counterfactual with a collision block reports what would have run; journal size per day stays within a stated bound.

## Risk or cost
Medium: journal size and replay cost.

## Visual change
No
