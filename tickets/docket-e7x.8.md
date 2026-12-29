---
id: docket-e7x.8
title: "Mac updater crashes when a hand install holds the install lock"
type: bug
status: closed
priority: 2
parent: docket-e7x
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-22
closed: 2026-12-23
close_reason: "merged #569 as 4e42fd8946880cd9cc3576fba997723eb0f17bc5"
stage: "end"
---

## For you
When a hand install is running while the Mac updater wakes, the updater records "waiting for the install lock" and tries again later, instead of crashing with a traceback.

## Why now
2026-12-22, read-only on the Mac by the mac checks session: the updater's last error was a BlockingIOError from `install_lock` at 11:20, when the owner's `scripts/mac/install.sh` ran. The exception escapes `Updater.run` because `with locked_install():` sits outside its `try`.

## Touches
Paths: scripts/updater.py, scripts/enrollment.py

Catch the busy lock in `Updater.run` and record it as a retryable state, the same way a failed receipt read is handled.

## Leaves alone
What the lock protects; the install script.

## How to check
- Test: with the install lock held by another process, `Updater.run` returns a retryable state and no traceback, and the next run after the lock is released proceeds.

## Risk or cost
Small.

## Visual change
No

## Notes
- 2026-12-22 user: 2026-12-22 coordinator t5cg: mac/t28 at 6f86e6b9: both lock tests pass (Ran 2, OK); CLI builds clean; live updater unchanged. Publish after docket-e7x.4 merges.
