---
id: docket-0na
title: "Move docket's main checkout onto its work branch"
type: task
status: in_progress
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-19
closed: null
close_reason: null
---

## For you
Docket's main checkout sits on the work branch (feat/docket-dnc.37.3-split-desk), as docket.toml says, so skills' stricter sync-main (sk-4ue) keeps working for docket.

## Why now
skills is holding sk-4ue, which refuses sync-main, retire and records when the main checkout isn't on the work branch. Today it is on main: 1483 commits behind the work branch, with about 715 uncommitted records paths (tickets/, builds/) that would collide on a switch.

## Touches
The main checkout's branch and its uncommitted records; a records pull request (or several) to the work branch.

## Leaves alone
Code, the work branch's history, main's history, other repos.

## How to check
git -C the main checkout shows the work branch, a clean tree after the records PRs merge, and closeout sync-main, retire and records run without refusing.

## Risk or cost
A records PR or two to approve. The switch must not drop any local ticket or build record: list the paths before and after.

## Visual change
No

## Notes
- 2026-12-19 docket: Backlog: Created without an approved epic
