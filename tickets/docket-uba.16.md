---
id: docket-uba.16
title: "Port the Graph and layout window tests to the board"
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
close_reason: "Merged into feat/docket-uba.7-board-only as 162de1cb"
---

## For you
More of the window tests run against the board instead of the retired Go flow, so docket-uba.7 finishes sooner. Nothing changes in what you see.

## Why now
Owner-chat instruction 951f00e0d26a: split the rest of docket-uba.7 by test file so it doesn't run one agent at a time. docket-uba.14's agent filled its context with these modules still to sweep. This ticket takes the Graph and layout modules, so the two can run side by side.

## Touches
- Only these files under `crates/docket-window/src/input_tests/`: `graph_backlog`, `graph_fit`, `graph_stages`, `graph_unblocks`, `graph_input`, `graph_arrows` (if present), `reveal_bounds`, `scroll_padding` and `stalled_asks`, including their subfolders. Nothing else. The shared helpers in `input_tests.rs` stay docket-uba.14's.
- Base and merge target: `feat/docket-uba.7-board-only`, never main.

## Leaves alone
Production code (docket-uba.7). Every other window test file (docket-uba.14). Graph's look. The rules in docket-uba.7's brief: port active tests through board moves, delete only tests of retired controls, waive nothing, never make Go live again, never lower the lint floor.

## How to check
- `cargo test -p docket-window --lib input_tests::<module>` passes for each listed module on the combined branch.
- The report names, for every deleted test, the retired control it covered.

## Risk or cost
Low. Tests only.

## Visual change
No

## Notes
