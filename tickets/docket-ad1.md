---
id: docket-ad1
title: "Updater relaunch test launches a scratch Docket.app on macOS"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: docket-iim
labels: []
created: 2026-12-17
closed: 2026-12-18
close_reason: "Merged as pull request 354; full Mac check pending on work_mac."
---

## For you
The full Mac check (scripts/mac/check.sh --full, and cargo test -p docket-cli --test updater) runs on a Mac without launching any app. Today ScheduleRollout.test_cli_relaunch_handoff_closes_old_window_and_verifies_new_revision in scripts/updater_checks.py runs updater_schedule.py as a real subprocess on darwin: it builds and codesigns a scratch Docket.app with the live bundle id and runs 'open -n' on it through LaunchServices. That is a real launch, and it likely times out because open does not pass XDG_RUNTIME_DIR. Found by the work_mac check of docket-iim at c3af265c. Fix: run that subprocess as Linux through the runpy wrapper test_cli_entrypoint_headless uses (docket-lqi.33), or skip it on darwin with a reason. The updater itself and the other updater tests stay as they are.

## How to check
On work_mac at the fix's head, in a fresh checkout with made-up data: scripts/mac/check.sh --full and cargo test --locked -p docket-cli --test updater pass, and no Docket.app is opened.

## Visual change
No

## Notes
- 2026-12-17 docket: Backlog: Created without an approved epic
