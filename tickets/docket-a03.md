---
id: docket-a03
title: "A project can name its work branch without a commit on its default branch"
type: task
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-18
closed: 2026-12-19
close_reason: "Merged as pull request 382."
stage: "end"
---

## For you
A project whose default branch is production and whose work branch is a different branch (for example staging) can tell docket its work branch before any docket.toml reaches production, so docket never treats production as the work branch. Requested from another machine's project moving off the linked-repo setup.
## Why now
Today, without a link, docket reads work_branch from docket.toml on origin/<default>, so until that file reaches the default branch docket uses the default branch as the work branch.
## Touches
How docket resolves a project's work branch (docket branch, ready's base, publish targets, the merge rules): a local registration setting, or reading docket.toml from a named work branch; builder's call with reasons.
## Leaves alone
Linked repos; projects whose work branch is the default branch.
## How to check
In a scratch repo whose default branch has no docket.toml and whose staging branch does: after registering staging as the work branch, docket branch prints staging, builds start from it and pull requests target it.
## Risk or cost
Medium: the work branch feeds the merge rules; a wrong answer allows merges to the wrong branch.
## Visual change
No

## Notes
- 2026-12-18 docket: Backlog: Created without an approved epic
- 2026-12-19 user: 2026-12-19 coordinator: overlaps docket-sh3.7, which moves owner records from .git/docket to the data dir. Whichever merges second reconciles the work-branch file's location.
