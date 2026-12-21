---
id: docket-a5b
title: "Gate fails under load on the sixteen_pictures timing assert"
type: bug
status: closed
priority: 2
parent: null
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-20
closed: 2026-12-20
close_reason: "Merged as pull request 484."
stage: "end"
---

## For you
Gates stop failing at random when the machine is busy, so builds don't burn a gate slot on a rerun.

## Why now
2026-12-20, load average up to 348 after the reboot: the gate on the #461 undo failed `pulls::images::tests::sixteen_pictures` ('serial loading: 4.88s') and `input_tests::list_header::list_header_shows_quiet_legend_and_inline_search_hints` (list_header.rs:209, last record was not a Click with hit None). Both passed 3 of 3 alone and on identical code at a8a93c16.

## Touches
Those two tests: the pictures test should check that loading is concurrent without a wall-clock bound that load can break; the List header test should not depend on timing of the last input record.

## Leaves alone
Product code; other tests.

## How to check
Each test passes 20 runs in a row while another `cargo test -p docket-window` runs alongside, and still fails when its behavior is broken (serial loading; missing hint).

## Risk or cost
Small; two tests.

## Visual change
No

## Notes
- 2026-12-20 docket: Backlog: Created without an approved epic
