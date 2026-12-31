---
id: docket-uba.14
title: "Port the rest of the window tests to the board"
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
close_reason: "Merged into feat/docket-uba.7-board-only as b5f73e92"
---

## For you
The rest of the window tests run against the board instead of the retired Go flow, so docket-uba.7 finishes sooner. Nothing changes in what you see.

## Why now
Owner-chat instruction 951f00e0d26a: split the rest of docket-uba.7 by test file so it stops running one agent at a time. About 360 of the 489 failing window tests are outside `input_tests::wake`.

## Touches
- `crates/docket-window/src/input_tests.rs` (the shared helpers, owned by this ticket only) and every other file under `crates/docket-window/src/input_tests/` except `wake.rs` and `wake/`, which the sibling wake ticket owns. Also the few failing unit tests elsewhere in docket-window (`shot::tests`, `model::tests`). No production code.
- Base and merge target: `feat/docket-uba.7-board-only`, never main.

## Leaves alone
Production code, which stays docket-uba.7's. The wake tests. Graph. The rules in docket-uba.7's brief: port active tests through board moves, delete only tests of retired controls (Go approvals, Approve, the Backlog tab, Triage), waive nothing, never make Go live again, never lower the lint floor. Port active paths that moved (topbar and rail names, Research results, Set limit, Divider) rather than deleting their tests.

## How to check
- `cargo test -p docket-window --lib` passes on the combined branch apart from `input_tests::wake`.
- The report names, for every deleted test, the retired control it covered.
- Coverage of pull approval, questions, Steps, Stop and receipts is kept.

## Risk or cost
Low. Tests only.

## Visual change
No

## Notes
