---
id: docket-e7x.9
title: "Updater check-in reports the desktop's revision as the Mac's own when no managed build is active"
type: bug
status: closed
priority: 2
parent: docket-e7x
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-23
closed: 2026-12-23
close_reason: "merged #573 as b0731817059d58c9b8c74145e63ee9b9914a483e"
stage: "end"
---

## For you
A machine's check-in says what it really runs. A Mac that has never activated a managed build no longer reports the desktop's revision as its own, so "Still on <sha>" can be trusted.

## Why now
Owner chat, 2026-12-23 (instruction ed448cb54c01 on docket-e7x): after re-enrolling work_mac, its check-in read "Update failed: build. Still on 4e42fd8", but 4e42fd8 was the desktop's revision, installed minutes earlier, and the Mac was running much older code. In `scripts/updater_schedule.py` `_report_checkin` (line 516), `running_sha = active.revision if active is not None else candidate.revision`: with no active managed build, it sends the target as the running revision.

## Touches
`scripts/updater_schedule.py` `_report_checkin`: report the running revision as unknown, or the installed CLI's own revision, when no managed build is active. Plus the check-in consumer in docket (the machine strip and `docket updater check-ins --json`) so an unknown running revision reads as such rather than as current.

## Leaves alone
Enrollment, the build itself and activation.

## How to check
- A test in `scripts/test_checkins.py` (or the schedule tests): with no active build, the check-in's running revision isn't the candidate's; with an active build it is that build's revision.
- The window and the CLI show an unknown running revision as unknown, not "Still on <target>".

## Risk or cost
Small; the check-in format may need an optional or nullable field, which older desktops must still read.

## Visual change
No
