---
id: docket-p9m.13
title: "Pull requests screen shows carried approvals, blockers and release branches"
type: task
status: closed
priority: 2
parent: docket-p9m
blocked_by: ["docket-p9m.10","docket-p9m.11","docket-p9m.8"]
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-19
closed: 2026-12-20
close_reason: "Merged as pull request 466."
stage: "end"
---

## For you
On the Pull requests screen you see when an approval carried over, what blocks a pull request, and which pull requests are managed on GitHub.

## Why now
Merge-strategy spec (docs/specs/merge-strategy.md, design pack beside it), accepted in docket-q-07c4dc907d74a354; breakdown approved in docket-q-d8480292c2152481.

## Touches
Pull request rows in the window.

## Leaves alone
The verdict; Approve stays available on blocked rows.

## How to check
Settled by the design round: a carried approval shows as Approved with a line naming the carry; an open blocker shows as a line under the status; a release-branch pull request shows as managed on GitHub with no Approve.

## Risk or cost
Low.

## Visual change
Yes

## Details
Spec decision 24. Design round first (mockups only, pictures for each state); build only after the owner picks.

## Notes
