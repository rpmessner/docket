---
id: docket-dnc.37.11
title: "Interaction log: record Mark all go and its Undo"
type: bug
status: closed
priority: 2
parent: docket-dnc.37
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "Batch go, its Undo and failed batches are each recorded with scope, count and ids; the summary counts them; gate passes."
---

## Problem
Owner, 2026-12-13: "did we log the 'mark all go' button anywhere?" No. A single Mark go is recorded as a navigation event (Go); the batch control added in docket-dnc.37.7 and its Undo write no record of their own, so the log cannot show how often the batch is used, how many tickets it marked, or how often it is undone.

## Acceptance
- [ ] Pressing a batch control records one event: scope (this epic or all epics), the epic when scoped, how many tickets, and their ids
- [ ] Undo records one event naming how many marks it cleared; a failed batch records the failure and marks nothing
- [ ] The hover preview is not logged
- [ ] `docket ui events --summary` (or its equivalent) counts them
