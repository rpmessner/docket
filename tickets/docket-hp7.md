---
id: docket-hp7
title: "Docket answers what the coordinator scripts now work out for themselves"
type: epic
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-15
closed: 2026-12-15
close_reason: "All tickets closed"
---

## For you

Agents stop less often for the wrong reason and each turn ends faster: questions about the record (what is stalled, which holds are stale, is this design approved, is this pull request body complete) are answered by docket in one call instead of by Python scripts that copy docket's rules.

## Why now

On 2026-12-15 you asked: "let's critique our integrations with our various python scripts and see if things can be brought inside the app if appropriate and it would make things faster". A read-only review measured the scripts and found record logic copied out of docket into Python, some of it already disagreeing with docket.

## Touches

New read-only docket queries; the scripts in the skills and dotfiles repositories then call them (their coordinators do that part).

## Leaves alone

Scripts that drive git, GitHub, worktrees and Herdr terminals stay in the skills: that is glue between Herdr and docket, by the standing rule "Herdr runs, docket records".

## How to check

Each child has its own check. Done when the scripts no longer contain a second copy of any docket rule.

## Risk or cost

Work spans three repositories; docket's part lands first and the scripts switch over after.

## Visual change

No

## Notes
- 2026-12-15 docket: Backlog: Deferred by request
