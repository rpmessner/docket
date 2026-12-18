---
id: docket-q4v
title: "Formal check: merge only to the permitted target at the approved commit"
type: feature
status: closed
priority: 2
parent: null
blocked_by: ["docket-f92"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-17
closed: 2026-12-18
close_reason: "Merged as pull request 360."
---

## For you
A formal check proves no merge command runs for a linked repo unless the target is permitted and the approved commit is the current one.

## Why now
Owner request (relayed by mac/t28, 2026-12-17), D5 of the linked code repo split. Rules to hold in the model: only the exact approved commit merges; only the permitted target; only recorded pull requests; a stacked one isn't approvable before its parent merges; a merge needs a passing test against the latest work branch, read again at merge time.

## Touches
The verify-merge model and corpus, and the merge guard's policy (with the matching skills work).

## Leaves alone
The guard's rules for repos without a link.

## How to check
The verify-merge run covers each rule above, and a deliberate weakening (e.g. dropping the target check) makes it fail.

## Risk or cost
Needs the matching skills change merged first.

## Visual change
No

## Notes
- 2026-12-17 docket: Backlog: Created without an approved epic
- 2026-12-17 user: 2026-12-17 also waits on the skills merge ticket sk-18v in work_mac's skills repo (owner, relayed by mac/t28).
