---
id: docket-4u1
title: "Send back test fails with an empty data folder, blocking a passing gate"
type: bug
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
close_reason: "Merged in #706"
---

## For you
`scripts/gate.sh` passes in a build's isolated test setup, so docket can record a passing gate on each pull request. Your instruction 2428031b5471 on docket-uba needs that before merges stop waiting for your Approve.

## Why now
In every build today the full gate stopped at one test, `owner_unfixable_picture_offers_send_back` (`crates/docket-window/src/input_tests/pull_buttons.rs`), at `assert!(saved.is_some())`. Builds run tests with a fresh, empty private `XDG_DATA_HOME`, and the test then finds no saved send-back record. It fails the same way on clean main 4991b79b. Recording only checks that really passed, no pull request can record a full gate pass, so the Prototyping type can never allow a merge. docket-rbu covered the same failure and was closed as stale before the instruction made it block.

## Touches
- That test, or the send-back save it checks (`crates/docket-core/src/pull/sent_back.rs`), whichever the bug is in

## Leaves alone
- What Send back does for the owner, and every other test

## How to check
1. With a new, empty private `XDG_DATA_HOME` and `TMPDIR`, `scripts/gate.sh` passes on Rust 1.101.0.
2. The test still fails if the Send back click stops saving its record.
3. Send back in the window still saves a record you can read with `docket pull sent-back <url>`.

## Risk or cost
Small. A test-isolation or missing-folder fix.

## Visual change
No

## Notes
- 2026-12-29 docket: Backlog: Deferred by request
