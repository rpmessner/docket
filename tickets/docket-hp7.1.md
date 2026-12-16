---
id: docket-hp7.1
title: "One docket call for the whole board: stale holds, finished epics, hidden approvals"
type: feature
status: closed
priority: 1
parent: docket-hp7
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-15
closed: 2026-12-15
close_reason: "Pull request 225 merged; docket stalled --json returns the board keys on the real repository after install (fc0a461)."
---

## For you

The check that runs at the end of every coordinator turn takes about 0.45 s instead of 1.2 s per repository, and docket and the scripts can no longer disagree about what is stalled.

## Why now

On 2026-12-15 you asked: "let's critique our integrations with our various python scripts and see if things can be brought inside the app if appropriate and it would make things faster". A read-only review measured the scripts and found record logic copied out of docket into Python, some of it already disagreeing with docket. go-state.py spawns docket at least seven times and re-derives hold staleness and finished epics. The copies have drifted: docket applies the grace period only to rescope holds, Python to every hold; docket counts open descendants for a finished epic, Python direct children. The stop hook also runs `docket stalled` twice.

## Touches

`docket stalled --json` (or a new `docket board --json`) gains stale holds, finished epics, approved work outside the queue and, when Herdr answers, builds with no report. Decide which staleness rule is right first.

## Leaves alone

Launching and closing builds. Text output of existing commands.

## How to check

On this repository the new call returns everything go-state.py returns today, in one process; a test fixes each rule; timing recorded before and after.

## Risk or cost

Changing the staleness rule changes when coordinators are stopped; the choice goes to you if the two rules give different answers on real data.

## Visual change

No

## Notes
- 2026-12-15 docket: Backlog: Deferred by request
