---
id: docket-lqi.31
title: "Mac: pull-hold step test fails on accept WouldBlock"
type: bug
status: in_progress
priority: 2
parent: docket-lqi
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-17
closed: null
close_reason: null
---

## For you
`scripts/mac/check.sh --full` passes the CLI tests on the Mac again.

## Why now
work_mac check docket-lqi.30-check at 89f9b1e1 (2026-12-17): `steps.rs` `tests::pull_hold_names_the_pull_without_a_step_until_merged_or_closed` fails every run and alone, panicking at steps.rs:161 on `listener.accept()` unwrap with WouldBlock (os 35). It passed alone on the Mac at 4b7b2769, so it is new since; likely source docket-x44 (c0f23339, sends verified closed and merged pulls to the running window over its socket).

## Touches
That test's socket fixture, or the pull notification it now triggers.

## Leaves alone
The pull notification behaviour on Linux.

## How to check
The test passes on work_mac alone and in three `check.sh --full` runs (via the work_mac docket session); Linux gate passes.

## Risk or cost
Small; Mac CLI tests red until fixed.

## Visual change
No
