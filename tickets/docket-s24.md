---
id: docket-s24
title: "Cut docket's GitHub use so the shared account stays under its limits"
type: epic
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: docket-zoc
labels: []
created: 2026-12-25
closed: 2026-12-25
close_reason: "All three merged: #604 idle reads back off, #606 cheaper list reads, #607 refusals logged. README line in the docs/docket-s24-readme pull request."
---

## For you
Docket stops using a large share of the account's GitHub allowance in the background, so a busy day no longer locks every window and coordinator out of GitHub.

## Why now
On 2026-12-25 GitHub refused every GraphQL request for the account, which disabled the Approve button and made coordinators misread open pull requests. The docket-zoc audit measured one window alone at about 1,570 GraphQL points an hour, about 30% of the 5,000 allowance.

## Touches
- The window's pull request refresh: which repos it reads, how often and which fields
- What docket records when GitHub refuses a read

## Leaves alone
- Coordinator and dispatch scripts in skills
- GitHub Actions workflows

## How to check
With one window open and the Pull requests screen closed, GraphQL points used per hour (`gh api rate_limit`) fall well below ~1,570, and the next refusal is explained by a log line.

## Risk or cost
Reading less often can leave the Pull requests screen stale; each child ticket keeps the screen fresh when it is open.

## Visual change
No

## Details
From the docket-zoc audit, `notes/2026-12-25-research-github-usage.md`. Deferred: sharing one reader across windows, only if two windows still go over budget after these.

## Notes
- 2026-12-25 docket: Backlog: Created without an approved epic
