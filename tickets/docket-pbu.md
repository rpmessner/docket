---
id: docket-pbu
title: "Notices: no merged notice to the session that merged; no ready notice while a sync moves ticket files"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-13
closed: 2026-12-13
close_reason: "Ready notices wait for a second full read; merged notices go once to the approval's recipient; answers and step outcomes are immediate; table tests and gate pass."
---

From the skills coordinator 2026-12-13; this coordinator sees both daily.

1. '[docket] <repo> #N merged' reaches the coordinator that itself ran the merge. It is noise there.
2. '[docket] ready: <id>' fires while ticket files move during a main-checkout sync: a closed ticket was announced ready twice. Also announced: tickets already building.

Belongs with the docket-dnc.38 re-scope (that ticket cannot take notes until the owner runs the go migration).

## Acceptance
- [ ] A ready notice is sent only after the tree has been stable for one refresh and the ticket is still ready, approved and not building or held.
- [ ] Decide and state whether the merged notice is dropped for the merging session (how would docket know?) or reworded so it needs no action.
- [ ] Tests with a recording hc for a sync that moves a closed ticket file.
