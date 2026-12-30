---
id: docket-cc1
title: "Main passes its lint check on Rust 1.101"
type: chore
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-29
closed: 2026-12-29
close_reason: "Merged in #700"
---

## For you
Main passes its full checks again on the current Rust. Nothing you see changes.

## Why now
This machine's Rust moved from 1.100.1 to 1.101.0 on 2026-12-29. Its lint check now fails on main in seven places, so every build's full check stops at that step before the tests run. docket-8xg.8, docket-boo.9 and docket-boo.16 are building now and all hit it.

## Touches
- crates/docket-core: config.rs, herdr.rs, slots/history.rs
- crates/docket-window: backlog.rs, menu/popup.rs, pulls/images/queue.rs

## Leaves alone
- Behavior: these are lint fixes only (five items after a test module, two Box::pin that can be pinned in place)

## How to check
On Rust 1.101.0, `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` passes on the branch.

## Risk or cost
Small: under 50 changed lines, no behavior change.

## Visual change
No

## Notes
- 2026-12-29 docket: Backlog: Deferred by request
