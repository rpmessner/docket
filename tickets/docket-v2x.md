---
id: docket-v2x
title: "Linked repo: only the permitted target branch can be approved"
type: feature
status: in_progress
priority: 2
parent: null
blocked_by: ["docket-uh3"]
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-17
closed: null
close_reason: null
---

## For you
In a linked repo, the link names the only target branch a pull request can be approved for. A pull request with any other target shows no Approve, and the approval check answers "not approved", even for an approval recorded earlier. Copy: "You merge and deploy this one yourself."

## Why now
Owner request (relayed by mac/t28, 2026-12-17), D2 of the linked code repo split. Today the decision state does not look at the target branch at all.

## Touches
Pull request approval state in the window, and the approval check the merge guard reads.

## Leaves alone
Repos without a link.

## How to check
- An approved pull request whose target changes on the forge stops being approved.
- The window and the check refuse separately, each with tests.

## Risk or cost
Touches the merge approval path; verify with the verify-merge skill.

## Visual change
Yes

## Notes
- 2026-12-17 docket: Backlog: Created without an approved epic
