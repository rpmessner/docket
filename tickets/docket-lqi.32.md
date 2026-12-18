---
id: docket-lqi.32
title: "Mac: colour sampling tests miss e6e9ef; two wake tests flaky under load"
type: bug
status: closed
priority: 2
parent: docket-lqi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-17
closed: 2026-12-17
close_reason: "Merged as pull request 335."
---

## For you
`scripts/mac/check.sh --full` passes the window colour tests on the Mac.

## Why now
work_mac check docket-lqi.30-check at 89f9b1e1 (2026-12-17): `input_tests::colours::zero_count_has_a_neutral_tile` ("test-1 Blocked 0 missing e6e9ef") and `input_tests::pull_buttons::check_fill_continues_through_view_run` ("Tests name missing e6e9ef") fail every run and alone, both panicking at colours.rs:41. Both also fail alone at 4b7b2769, so they predate it. Also seen once each under load average 27–35, passing 3/3 alone: `input_tests::wake::coordinator_failures`, `input_tests::wake::scoped::mac_focus_is_independent_of_live_labels_and_wake`.

## Touches
The colour sampling helper at colours.rs:41 on Retina/macOS rendering, and the two wake tests' timing under load.

## Leaves alone
Colours themselves.

## How to check
Both colour tests pass on work_mac alone and in three `check.sh --full` runs; the two wake tests pass under load; Linux gate passes.

## Risk or cost
Small; Mac window tests red until fixed.

## Visual change
No

## Notes
- 2026-12-17 user: Confirmed on work_mac at 6705c784: input_tests::colours::zero_count_has_a_neutral_tile and input_tests::pull_buttons::check_fill_continues_through_view_run, both 'missing e6e9ef' at colours.rs:41; nothing else fails.
- 2026-12-17 user: work_mac check docket-lqi.32-check2 at 1f70a7e4 (pull request 335): updater test passes alone; check.sh --full passes all 8 steps with no failing tests.
