---
id: docket-xg4.47
title: "Keep three footer stalled-button checks from the closed pull request 479"
type: task
status: closed
priority: 3
parent: docket-xg4
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-21
closed: 2026-12-23
close_reason: "merged #557 as 5b8f202077fc22e94533897d96ae6cd9257e6e0e"
stage: "end"
---

## For you
Three checks on the footer's stalled button that only the closed pull request 479 had are kept, so a later change cannot quietly break them. Nothing you see changes.

## Why now
Pull request 479 (docket-xg4.37.2) was closed as superseded by pull requests 502 and 496. Its last round found no product code worth keeping but three rendered assertions `main` lacks. Full detail, with the nearest existing test and fixture for each: `builds/docket-xg4.37.2/report-r2.md`, section B.

## Touches
Window tests only, under `crates/docket-window/src/input_tests/`:
1. The full "N stalled" label lies inside its button at 1198 dark and 658 light (next to `footer_scope.rs` `capacity_has_scope_at_both_footer_widths`).
2. A visible non-zero stalled button disappears when the live build reading goes from known to unknown in the same session (reuse `stalled_display.rs` `fixture`).
3. An unreadable question does not raise the displayed count: "4 stalled", not "5 stalled" (next to `stalled_display.rs` `unreadable_hold_and_question_are_blocked_on_board_and_list`).

## Leaves alone
Product code and the look of the window. If a check fails on `main`, that is a finding to report, not something to fix here.

## How to check
The three tests exist and pass; each fails when its guarded behavior is broken by hand (say how you broke it).

## Risk or cost
Small; test only.

## Visual change
No
