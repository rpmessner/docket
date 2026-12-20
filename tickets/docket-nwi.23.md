---
id: docket-nwi.23
title: "A build that starts on its grant and goes idle still uses the grant"
type: bug
status: closed
priority: 2
parent: docket-nwi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-19
closed: 2026-12-19
close_reason: "Merged as pull request 426."
stage: "end"
---

## For you
A build started on time keeps its project out of a pause even if its turn ends before docket's next read, for example while it waits for a merge.

## Why now
Seen 2026-12-19 with skills' sk-2vn (t357): started at 23:08Z on its grant, then idle waiting on its coordinator. herdr.rs live_snapshot counts only Turn::Building terminals in builds, so capacity listed sk-2vn under granted, not running; at the 10-minute lapse the grant reads unused and pauses skills (pause.rs GrantLapsed).

## Touches
How a grant is matched to its start: any live terminal labelled with the granted ticket (any turn state) uses the grant. Whether an idle build still counts against the running total is a separate decision; keep today's count unless the spec says otherwise.

## Leaves alone
The 10-minute lapse for grants nothing started on; pause rules.

## How to check
Fixture: grant X, a live terminal ticket=X with status done appears before the deadline: no lapse line and no pause; with no terminal the grant still lapses and pauses.

## Risk or cost
Small to medium: slot accounting for every project.

## Visual change
No

## Notes
