---
id: docket-0my
title: "Optional: the coordinator may merge a tickets-only pull request into the work branch without Approve"
type: task
status: closed
priority: 2
parent: null
blocked_by: ["docket-nu9"]
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-18
closed: 2026-12-19
close_reason: "Merged as pull request 396."
stage: "end"
---

## For you
Per project and off by default, a pull request that changes only tickets/ (a records pull request) into the work branch can be merged by the coordinator once its checks pass, without your Approve. Requested from another machine's project.
## Why now
Records-only pull requests wait on the owner for no review value on that project.
## Touches
docket pull show's verdict (a new reason for an allowed records-only merge: every changed path under tickets/, target is the work branch, checks pass, the project setting is on), the project setting, and the merge guards in dotfiles and the skills house-guard, which today require owner approval (asked first).
## Leaves alone
Any pull request touching a path outside tickets/; projects without the setting. This changes the house rule 'merge only after the owner's Approve' for those pull requests only, so it needs the owner's Go and the guard changes reviewed.
## How to check
In a scratch repo with the setting on: a pull request changing only tickets/ into the work branch with passing checks is allowed; adding any other path, targeting another branch, failing checks or turning the setting off refuses it; verify-merge covers each.
## Risk or cost
High: relaxes a merge guard; path checks must use the pull request's full file list at the pinned head.
## Visual change
No

## Notes
- 2026-12-18 docket: Backlog: Created without an approved epic
- 2026-12-19 user: Coordinator instruction 2026-12-19: owner picked A on docket-q-1accdba2dd1b728a. Records-only merges cover tickets/ and builds/; anything else disqualifies. Tests for builds/-only, mixed, and one outside file. Then republish to #396; the owner approves the new head.
