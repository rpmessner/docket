---
id: docket-uh3
title: "Link a ticket folder to a separate code repo"
type: feature
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-17
closed: 2026-12-17
close_reason: "Merged as pull request 329."
---

## For you
A private ticket folder can drive work in a separate code repo: tickets, questions, steps and Go marks live in the ticket folder; branches, worktrees and pull requests come from the linked code repo. Nothing is written to the code repo.

## Why now
Owner request (relayed by mac/t28, 2026-12-17; broken into tickets with the owner's approval, each needs its own Go): support a private ticket folder linked to a separate code repo.

## Touches
The ticket folder's committed settings (docket.toml): name a code checkout and its work branch. Repo resolution for builds, worktrees, branches and pull request reads.

## Leaves alone
Repos without a link behave as before.

## How to check
- The ticket folder may have no remote.
- The code repo may sit inside the ticket folder, ignored by Git.
- The work branch comes from the link even when the code repo's default branch differs.
- A missing or unreadable code repo is named in the window, and tickets stay readable.
- Other repos behave as before.

## Risk or cost
Medium: repo resolution is used widely.

## Visual change
Yes

## Notes
- 2026-12-17 docket: Backlog: Created without an approved epic
- 2026-12-17 user: 2026-12-17 design round report: builds/docket-uh3/report.md (implementation plan included); mockups kept on local branch design/docket-uh3-art (e933f9e6).
- 2026-12-17 user: 2026-12-17 matching launcher change filed in skills as sk-rwl (Backlog; merge after docket-uh3).
