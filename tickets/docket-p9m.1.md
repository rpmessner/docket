---
id: docket-p9m.1
title: "Where does work land by default: main or a work branch?"
type: decision
status: closed
priority: 2
parent: docket-p9m
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["wayfinder:grilling"]
created: 2026-12-19
closed: 2026-12-19
close_reason: "Main by default; a work branch only for changes that must not reach main half-done, named for its epic with an end condition; per-repo release flows such as staging to production are allowed."
---

## For you
Decide the default target for build pull requests.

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
Should build pull requests target main directly by default, with any other work branch only by exception (and if so, which exceptions)? Or should each project keep a work branch that merges into main on a schedule?

## Notes
- 2026-12-19 user: Owner, 2026-12-19 (docket-q-2537d11489b002c6): yes. Work lands on main by default in every docket-tracked repo. A separate work branch is only for a change that must not reach main half-done, named for its epic, with a recorded end condition. Exception noted: some repos have their own release flow. One work_mac project promotes a staging branch to production, merged by hand in GitHub's interface for now; it is the only production app, and the rest are prototypes or personal projects.
