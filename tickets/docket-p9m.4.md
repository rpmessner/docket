---
id: docket-p9m.4
title: "What happens when a sibling merge makes a pull request stale or conflicted?"
type: decision
status: closed
priority: 2
parent: docket-p9m
blocked_by: ["docket-p9m.6","docket-p9m.7"]
related: []
supersedes: []
discovered_from: null
labels: ["wayfinder:grilling"]
created: 2026-12-19
closed: 2026-12-19
close_reason: "Behind-only merges as is; the coordinator merges a clean tip without a round and approval carries over (docket verdict rule); real conflicts take a round and fresh approval; pictures only when visual files changed."
---

## For you
Decide how approved or pending pull requests stay current.

## Why now
Part of the merge-strategy map (docket-p9m); you picked the full strategy for all repos (docket-q-9d8edb3df0eb1c8c).

## Touches
A decision recorded on this ticket; no code.

## Leaves alone
Everything outside this question.

## How to check
The resolution note answers the Question.

## Risk or cost
None until the spec.

## Visual change
No

## Details
### Question
When another merge moves the tip, which pull requests must merge it, who does it (build round, coordinator, automation), and when does that need fresh owner approval versus a tip-only merge with no other change? Includes retaking pictures.

## Notes
- 2026-12-19 user: Owner, 2026-12-19 (docket-q-a9269db7905f008e): yes. A pull request that is only behind merges as is. On conflict, the coordinator merges the new tip in without a build round. Approval carries over when the new head's first parent is the approved head, its second parent is the base tip, and there are no other changes; docket's verdict checks this. A real conflict goes back to the build and needs fresh approval. Pictures are retaken only when a visual change's files changed in the merge.
