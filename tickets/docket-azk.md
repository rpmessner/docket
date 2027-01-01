---
id: docket-azk
title: "Clear or dismiss Still not delivered answer cards when the Foreman run has ended"
type: bug
status: open
priority: 1
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: ["design"]
created: 2026-12-31
closed: null
close_reason: null
---

## For you
If a Foreman run exits right before you submit an answer to its question, the Review desk no longer traps you on a permanent "Still not delivered / Resend" card with no way to dismiss it.

## Why now
On 2026-12-31, `docket-skc.10`'s builder exited 3 seconds before the owner answered `docket-q-f14d7cd7eb886c48`. Docket saved the answer, failed to deliver it to the dead run, and left "Still not delivered / Your answer is saved / Resend" stuck in Review desk with no dismiss button and no auto-clear when the run is finished.

## Touches
- `crates/docket-window/src/view/needs_you/delivery.rs` (and the delivery state tracking):
  - Automatically clear an undelivered-answer notice when its Foreman run is finished/failed or the asking terminal is gone.
  - Add a Dismiss button beside Resend on `Still not delivered` cards so the owner is never trapped by a stale delivery failure.
- Input tests in `crates/docket-window/src/input_tests/` covering both auto-clear on finished run and manual Dismiss.

## Leaves alone
- Normal answer delivery to live terminals and live Foreman runs.
- Saving the answer itself to the question record.

## How to check
- `scripts/gate.sh` passes.
- Answer a question whose Foreman run has already finished: either no `Still not delivered` card appears, or clicking Dismiss removes it cleanly without relaunching the window.

## Risk or cost
Low; small fix in `docket-window` delivery UI.

## Visual change
Yes
