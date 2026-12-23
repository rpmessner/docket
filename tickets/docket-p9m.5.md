---
id: docket-p9m.5
title: "How is merge order between dependent pull requests recorded and enforced?"
type: decision
status: closed
priority: 2
parent: docket-p9m
blocked_by: ["docket-p9m.6"]
related: []
supersedes: []
discovered_from: null
labels: ["wayfinder:grilling"]
created: 2026-12-19
closed: 2026-12-19
close_reason: "Merge order is a ticket dependency (cross-repo allowed); the merge verdict refuses while a blocker is open."
---

## For you
Decide how ordering between pull requests, including across repos, is kept.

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
Merge order between pull requests (for example skills sk-vk9 before docket #415) is kept with hand-made holds. Should docket record it as data (a pull-to-pull or ticket dependency) that the merge guard or closeout enforces, and how do cross-repo orders work?

## Notes
- 2026-12-19 user: Owner, 2026-12-19 (docket-q-a9269db7905f008e): yes. Merge order is a ticket dependency, including across repos. The merge guard refuses a pull request whose ticket has an open blocker; no hand-made holds.
