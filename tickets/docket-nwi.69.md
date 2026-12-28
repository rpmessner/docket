---
id: docket-nwi.69
title: "Collision report test ignores Git's transient lock files"
type: bug
status: closed
priority: 2
parent: docket-nwi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-27
closed: 2026-12-27
close_reason: "Merged in #646"
stage: "end"
---

## For you
One script test sometimes fails a gate for no reason: it compares Git's object folder before and after, and Git can remove a temporary lock file in between. The build then waits for a full rerun of the gate, about 35 minutes.

## Why now
docket-n0r.16's final gate failed on it on 2026-12-27, then passed on an unchanged retry.

## Touches
- `scripts/test_collision_report.py`, `ReportTest.test_trial_uses_later_head_when_the_published_pull_moves_to_the_pilot_target` (line 211), and the fixture's snapshot of `.git/objects`.

## Leaves alone
- The collision report itself.
- What the test proves: that the trial leaves the repository's objects untouched.

## How to check
- The snapshot ignores Git's transient lock files, such as `maintenance.lock`, or the fixture turns off background maintenance.
- A test that adds and removes a lock file between the snapshots still passes, and one that adds a real object still fails.

## Risk or cost
Low. Test-only.

## Visual change
No

## Details
Failure log: `builds/docket-n0r.16/gate-fail-1.log`. The two `.git/objects` lists differed only by `maintenance.lock`.

## Notes
- 2026-12-27 docket: Backlog: Deferred by request
