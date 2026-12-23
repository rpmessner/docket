---
id: docket-p9m.19.8
title: "Pull observations drop a row when another process briefly holds their lock"
type: bug
status: closed
priority: 1
parent: docket-p9m.19
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-20
closed: 2026-12-22
close_reason: "Merged as pull request 509: pull observations wait for the records lock instead of failing, and report recording errors."
stage: "end"
---

## For you
The window records each pull request's head and target when it refreshes, and the week-end collision score (docket-p9m.19.4) is computed from those rows. A row can be lost without any message when the recorder finds its lock busy, so the score can undercount.

## How to check
`cargo test -p docket-core --lib pull::observations` passes, including a new test that holds the observations lock from another handle for a moment and checks the row still lands. A recording failure that does happen is reported, not dropped.

## Visual change
No

## Details
`pull::observations::record_in` (crates/docket-core/src/pull/observations.rs) takes the directory lock with `try_lock()` and returns WouldBlock if it's held. The window calls it as `drop(observations::record(...))` (crates/docket-window/src/pulls/forge.rs), so the row is silently lost. An flock lock is shared with a forked child until it execs, so a process the window or a parallel test thread spawns at that instant can hold it briefly.

Seen in the gate: `pull::observations::tests::records_pin_changes_without_capacity_and_keeps_a_return_to_an_earlier_pin` failed with `Kind(WouldBlock)` at tests.rs:62, in a fresh tempdir with no other writer, on docket-nwi.31 merged with integration 333b2cb8 (builds/docket-nwi.31/gate-fail-2.log). docket-p9m.19.6 saw a similar one-off lock flake in the #487 retarget fixture.

Fix: wait for the lock (blocking `lock()` or a short bounded retry) instead of failing at once, and surface a recording failure instead of dropping it.

## Notes
