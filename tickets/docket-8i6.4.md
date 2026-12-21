---
id: docket-8i6.4
title: "Window: coordinator line follows the selected initiative"
type: task
status: closed
priority: 2
parent: docket-8i6
blocked_by: ["docket-8i6.1","docket-8i6.2"]
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-16
closed: 2026-12-16
close_reason: "Merged as pull request 292 (owner approved at b813f18e); installed and relaunched."
---

## For you
When you select an initiative, the window's coordinator line shows that initiative's coordinator (Focus, Start, Resume, Ended), and you can see which coordinator covers each initiative.

## Why now
Starting, focusing and resuming an initiative's coordinator is how you use the epic (decision 6, 15).

## Touches
The coordinator line follows the selection in the project picker and board; Start on an epic starts its coordinator; work approvals and the board show which coordinator covers each initiative. Exact look comes from a mockup round and your pick.

## Leaves alone
Everything else on screen. No chat session per initiative.

## How to check
After your pick: rendered tests for each state of the line (none, starting, live, ended, conflict) and for the coverage indication; your trial starting a coordinator for one real initiative.

## Risk or cost
Visible change; nothing is built before you pick a pictured option.

## Visual change
Yes

## Details
Spec: docs/specs/epic-coordinators.md (approved, docket-q-627a332bc926d3c7). Design pack: docs/specs/epic-coordinators.design.md. Breakdown: builds/docket-8i6/plan.md. Decisions 5, 6, 15 and the lifecycle table.

## Notes
- 2026-12-16 docket: Backlog: Deferred by request
