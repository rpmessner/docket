---
id: docket-lqi.33
title: "Updater schedule CLI test fails on the Mac: subprocess takes the Mac build path"
type: bug
status: closed
priority: 1
parent: docket-lqi
blocked_by: []
related: []
supersedes: []
discovered_from: docket-lqi.32
labels: []
created: 2026-12-17
closed: 2026-12-17
close_reason: "Merged as pull request 335 with docket-lqi.32."
---

## For you
work_mac's full check at pull request 335 (docket-lqi.32-check) failed one test from docket-2ht.3: ScheduleRollout.test_cli_entrypoint_headless_trigger_offline_and_incompatible (scripts/updater_checks.py, run by docket-cli --test updater, tests::local_rollout). It fails 3 of 3 alone on the Mac and passes on Linux.

Cause: the class patches sys.platform to linux in-process, but this test runs updater_schedule.py as a subprocess, which sees darwin and takes the Docket.app build path that the test's fake cargo can't satisfy, so nothing is installed and receipt.json is missing.

## Why now
Mac full checks must pass before Mac-touching pull requests merge.

## Touches
scripts/updater_checks.py only.

## Leaves alone
The updater and scheduler code.

## How to check
docket-cli --test updater passes on Linux and on work_mac.

## Risk or cost
Test-only.

## Visual change
No

## Notes
- 2026-12-17 user: Fixed in commit cf9a16a9 on fix/docket-lqi.32-mac-tests (pull request 335), by the coordinator while no build model was available.
- 2026-12-17 user: work_mac check docket-lqi.32-check2 at 1f70a7e4 (pull request 335): updater test passes alone; check.sh --full passes all 8 steps with no failing tests.
