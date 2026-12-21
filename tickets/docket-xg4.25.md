---
id: docket-xg4.25
title: "All projects pull requests as a decision queue"
type: feature
status: closed
priority: 2
parent: docket-xg4
blocked_by: ["docket-xg4.23"]
related: []
supersedes: []
discovered_from: docket-xg4.17
labels: ["design"]
created: 2026-12-17
closed: 2026-12-20
close_reason: "Merged as pull request 443."
stage: "end"
---

## For you
Build the approved All projects pull requests spec (docs/specs/all-projects-pulls.md on spec/docket-xg4.17-all-projects-pulls, approved in docket-q-fc3099612bc5511e): All projects uses the per-repo pull request card unchanged plus a repo chip, with every action (Approve, Send back, Chat, pictures, ticket links, right-click menu); Conflicts, Mergeable and checks always show; one Refresh for every repo with the oldest 'read Xs ago'; waiting first, oldest first across repos, then grouped by repo. Mockups first: the All projects screen comes to the owner as pictures.

## Why now
Spec docket-xg4.17 approved.

## Touches
The All projects Pull requests list, the shared pull request card, refresh across repos.

## Leaves alone
Approval and merge rules; the per-repo screen beyond the shared card.

## How to check
The spec's acceptance checks: same card and actions as the per-repo screen plus the chip; actions record against the right repo in a two-repo fixture; right-click works; one Refresh reads every repo; order as decided.

## Risk or cost
Touches the approval path's entry points; approval rules themselves unchanged.

## Visual change
Yes
