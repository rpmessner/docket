---
id: docket-hp7.3
title: "Docket reads a build's loop record as data"
type: feature
status: closed
priority: 3
parent: docket-hp7
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-15
closed: 2026-12-15
close_reason: "Pull request 224 merged; doc show loop returns JSON for a real loop after install."
---

## For you

One reader for a build's loop record instead of three slightly different ones.

## Why now

On 2026-12-15 you asked: "let's critique our integrations with our various python scripts and see if things can be brought inside the app if appropriate and it would make things faster". A read-only review measured the scripts and found record logic copied out of docket into Python, some of it already disagreeing with docket. go-state.py, launch.py and closeout.py each parse loop.md with their own regular expression, and two of them differ.

## Touches

`docket doc show loop <ticket> --json`: terminal, worktree, branch, round, state. Writing stays with the launcher.

## Leaves alone

The file's format.

## How to check

Every loop.md under builds/ parses; malformed ones are reported, not guessed.

## Risk or cost

Small.

## Visual change

No

## Notes
- 2026-12-15 docket: Backlog: Deferred by request
