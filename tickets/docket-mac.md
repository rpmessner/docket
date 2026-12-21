---
id: docket-mac
title: "Enrolled Macs never check in: hc exec gets no stdin and its output is base64"
type: bug
status: closed
priority: 1
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-20
closed: 2026-12-20
close_reason: "Merged as pull request 462."
stage: "end"
---

## For you
A Mac you enrolled with `scripts/bootstrap --enroll` shows up in the desktop window's machine check-ins, instead of the footer staying at "0 enrolled", and it follows the desktop's installs.

## How to check
After the fix, on the enrolled Mac wait one poll (5 minutes) or run its updater once. On the desktop, `docket updater check-in` has written a registry entry, the footer counts 1 enrolled, and the Mac's `schedule-status.json` no longer reads offline.

Found 2026-12-20 on the desktop. The owner enrolled a Mac, but the desktop has no check-in registry file at all, so nothing ever arrived. With hc 0.1.23 both desktop calls in the Mac updater fail:

1. The check-in (scripts/updater_checkins.py `send_desktop_checkin`) pipes the report into `hc exec --on <desktop> --json -- docket updater check-in --json` without `-i`. hc exec only passes stdin with `-i`, so the desktop receives nothing: `error: invalid check-in payload: EOF while parsing a value at line 1 column 0`. Adding `-i` delivers the payload (tested on the desktop).
2. `hc exec --json` returns `stdout` and `stderr` base64-encoded (`echo '{"version":1}'` comes back as `eyJ2ZXJzaW9uIjoxfQo=`). Both the check-in ack (`json.loads(reply['stdout'])`) and the desktop receipt read (scripts/updater_schedule.py, `parse_receipt(reply['stdout'])`) parse it as plain text. They fail and get reported as the desktop being unreachable.

The tests (updater_checks.py, test_checkins.py) fake `hc exec` with plain stdout and no `-i`, so they pass while the real path fails. The fix should pin the real hc contract, related to sk-d0k (hc version contract check), for example with a test against the real `hc exec` on the local machine.

## Visual change
No

## Notes
- 2026-12-20 docket: Backlog: Created without an approved epic
