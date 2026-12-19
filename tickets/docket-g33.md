---
id: docket-g33
title: "Flaky docket-core coordinator::parking test fails with WouldBlock"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-18
closed: 2026-12-18
close_reason: "Merged as pull request 375."
---

## For you
The full gate stops passing at random: a docket-core coordinator::parking test failed once with WouldBlock during docket-xg4.12's gate at 87fbc2ad (after docket-1i9 changed parking::change), passed 3 of 3 alone, and the gate passed on rerun.
## Why now
A flaky gate test costs a full gate rerun (about 7 minutes) under the shared lock and hides real failures.
## Touches
The parking tests and the file lock parking::change takes: a test that runs alongside another taking the same lock (shared temp path or a non-blocking lock attempt) gets WouldBlock.
## Leaves alone
Parking behaviour.
## How to check
Run the docket-core parking tests 50 times with RUST_TEST_THREADS=3: no failures; the cause is named in the fix.
## Risk or cost
Small.
## Visual change
No

## Notes
- 2026-12-18 docket: Backlog: Created without an approved epic
