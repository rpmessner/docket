---
id: docket-dnc.37.7
title: "Graph: mark every ready ticket of an epic, or of the whole view, go in one action"
type: task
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
close_reason: "Graph marks all ready work go per epic or across epics, with preview, receipt and exact Undo, one wake-up per batch; gate passes after merging main."
---

## What to build
Owner, 2026-12-13: "having a way to 'mark all go' on a graph view would be helpful". He uses Mark go on the Graph to see where work is held up; marking one node at a time is slow.

## Acceptance
- [ ] On the Graph, one control marks go every ticket that is ready and unmarked: per epic, and for everything shown
- [ ] It says how many it will mark before it does, and names them or shows them highlighted; one click to confirm, no dialog for a single ticket
- [ ] Blocked tickets are not marked (or: spec decides whether go can be set ahead on blocked work so it starts when unblocked; say which)
- [ ] The result is visible at once and can be undone as one action
- [ ] Each mark is recorded as the owner's, exactly as a single Mark go is; coordinators get one wake-up, not one per ticket
