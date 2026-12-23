---
id: docket-e7x.1
title: "Updater records why it rejected a desktop receipt"
type: task
status: closed
priority: 2
parent: docket-e7x
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-20
closed: 2026-12-20
close_reason: "Done inside docket-e7x.2, merged as pull request 478."
---

## For you
When a machine's updater refuses the desktop's receipt, its status file says which check failed, so a stuck machine can be explained without guessing.

## Why now
work_mac's updater rejected every poll on 2026-12-20 with schedule-status.json saying only {state: Scheduled, status: rejected}; the logs were empty, so the cause had to be inferred from the code (see the note on docket-e7x).

## Touches
scripts/updater_schedule.py: record the MalformedReceipt reason (for example 'revision not in published integration history') as last_error in schedule-status.json, and in the log.

## Leaves alone
Every receipt check and what it accepts.

## How to check
A fixture receipt whose commit is off the integration history leaves that exact reason in schedule-status.json; a good receipt clears it.

## Risk or cost
Small.

## Visual change
No

## Notes
- 2026-12-20 user: 2026-12-20 coordinator: covered by docket-e7x.2 (a56bf087): a rejected receipt now writes last_error with the MalformedReceipt reason to schedule-status.json and stderr. Close with e7x.2's PR; no separate build.
