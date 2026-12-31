---
id: docket-uba.15
title: "Port the command-line tests to the board"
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
close_reason: "Merged into feat/docket-uba.7-board-only as d9688409"
---

## For you
The command-line tests run against the board instead of the retired Go flow, so docket-uba.7 finishes sooner. Nothing changes in what you see.

## Why now
Owner-chat instruction 951f00e0d26a: split the rest of docket-uba.7 by test file so it stops running one agent at a time. The last full CLI run had 90 failures in 15 test files: coordinator, discovery, foreign, graph, guard, onboarding, questions, read, receipt, stalled_asks, stalled, steps, ticket_state, work_approval and write.

## Touches
- Every file under `crates/docket-cli/tests/`, owned by this ticket only. No production code.
- Base and merge target: `feat/docket-uba.7-board-only`, never main.

## Leaves alone
Production code, which stays docket-uba.7's. Window tests (docket-uba.13 and docket-uba.14). The rules in docket-uba.7's brief: port active tests through board moves, `ready --json`, `capacity --json` and the slot protocol, delete only tests of retired commands and controls, waive nothing, never make Go live again, never lower the lint floor. Keep coverage of exact approval, Stop, collisions, migration, slot and lifecycle.

## How to check
- `cargo test -p docket-cli --no-default-features` passes on the combined branch.
- The report names, for every deleted test, the retired command or control it covered.

## Risk or cost
Low. Tests only.

## Visual change
No

## Notes
