---
id: docket-uba.13
title: "Port the window wake tests to the board"
type: task
status: closed
priority: 2
parent: docket-uba
blocked_by: []
related: ["docket-uba.7"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-30
closed: 2026-12-30
close_reason: "Merged into feat/docket-uba.7-board-only as 185ad98c"
---

## For you
The window's wake tests run against the board instead of the retired Go flow, so docket-uba.7 finishes sooner. Nothing changes in what you see.

## Why now
Owner-chat instruction 951f00e0d26a: split the rest of docket-uba.7 by test file so it stops running one agent at a time. `input_tests::wake` has the most failing tests: 128 of 489 in the last full window run.

## Touches
- Only `crates/docket-window/src/input_tests/wake.rs` and `crates/docket-window/src/input_tests/wake/`. No production code and no other test file. The shared helpers in `input_tests.rs` belong to the sibling ticket that ports the rest of the window tests. If a wake test needs a new helper, put it inside the wake files.
- Base and merge target: `feat/docket-uba.7-board-only`, never main.

## Leaves alone
Production code, which stays docket-uba.7's. Other test files. Graph. The rules in docket-uba.7's brief: port active tests through board moves, delete only tests of retired controls (Go approvals, Approve, the Backlog tab, Triage), waive nothing, never make Go live again, never lower the lint floor.

## How to check
- `cargo test -p docket-window --lib input_tests::wake` passes on the combined branch.
- The report names, for every deleted test, the retired control it covered.
- Coverage of pull approval, questions, Steps, Stop and receipts is kept.

## Risk or cost
Low. Tests only.

## Visual change
No

## Notes
