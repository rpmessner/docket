---
id: docket-p9m.6
title: "What do GitHub merge queues, auto-update and rulesets offer these repos?"
type: decision
status: closed
priority: 2
parent: docket-p9m
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["wayfinder:research"]
created: 2026-12-19
closed: 2026-12-19
close_reason: "Results accepted"
---

## For you
Facts for the ordering and staleness decisions.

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
For public personal repos on GitHub today: merge queue availability and behaviour, 'require branches to be up to date', auto-update branch, rulesets, and what gh exposes for each. Which could replace hand ordering or tip merges, and how would they interact with head-pinned owner approval?

## Notes
- 2026-12-19 user: Findings: builds/docket-p9m.6/report.md. On personal-account repos, GitHub can't replace hand ordering: merge queue is organization-only; 'require up to date' forces new heads (fresh approval) on every sibling merge; Update branch automates clean tip merges but always makes a new head; rulesets don't order merges. A docket rule could keep approval when the new head's first parent is the approved SHA and its second parent is the base tip.
