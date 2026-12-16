---
id: docket-lqi.23
title: "Mac: make the full hosted test run pass after the six merged slices"
type: bug
status: closed
priority: 2
parent: docket-lqi
blocked_by: []
related: ["docket-lqi.15","docket-lqi.3","docket-lqi.9"]
supersedes: []
discovered_from: null
labels: []
created: 2026-12-15
closed: 2026-12-15
close_reason: "Pull request 216 merged: test-only fixes; full hosted Mac run 49595075309 passed on the branch."
---

## For you

The first full test run on a hosted Mac after the Mac slices merged failed. Nothing on Linux is affected and nothing you see changes. This makes that run pass, so the Mac slices are proven on a Mac and not only on Linux.

## Why now

Six Mac slices merged on 2026-12-15 (folders, idle reload, local dates, Command keys, Graph gestures, native chrome) with the promise of one full hosted Mac run afterwards. That run (GitHub Actions run 49589876351, `macos.yml` with `full=true`, integration branch at `b6527d1`) failed. The coordinator filed this from the run's log; you did not ask for it.

## Touches

Tests, and code only where a test shows a real Mac fault.

Command-line tests (`crates/docket-cli/tests/help.rs`), 2 of 11 failed:

- `summary_prints_actions_once_and_reads_older_log_records` and `window_commands_need_a_live_window`: `docket ui events` and `docket ui state` refuse the test's temporary folder: "must be a private directory owned by the current user (0700)". The private runtime folder check added for the Mac rejects the folder the tests create. Decide whether the tests must create it 0700 or the check is wrong for a folder the caller names.

Because that test program failed, later ones in the crate did not run, including `write::tests::note_dates_match_local_date` (the local-dates slice's only proof on a Mac).

Window tests (`crates/docket-window`, `input_tests`), 6 failed:

- `finished::finished_epic_views`: "missing Work approvals" among the hit targets.
- `machines::inline_machine`: `repo frame beta` extends past the project area.
- `projects::narrow_project_badges`: "missing project-05".
- `pane_pulls::screenshots::paired_pull_changes` and `paired_preference_survives_single_fallback`: the paired picture is not shown.
- `wake::steps::decision_strip`: the child test process failed.

The first three look like text being wider with the Mac's system font, so fewer things fit at the tested widths; confirm by measuring, do not assume. The picture tests and the decision strip need their own diagnosis.

## Leaves alone

Linux behaviour and Linux test expectations. The look of the window on either system. The workflow and lint files (protected: a change there needs the owner's yes first). The owner's Mac: no agent works on it.

## How to check

Start `macos.yml` with `full=true` on the branch: the run passes, and its log shows `note_dates_match_local_date ... ok`. `scripts/gate.sh` still exits 0 on Linux. Batch the hosted runs: collect fixes and run once, not per commit.

## Risk or cost

A width-dependent test could be loosened until it proves nothing: each one either gets a Mac expectation with the measured reason or the layout is fixed, and no assertion is deleted. Hosted Mac minutes cost more than Linux ones, hence batching. If a failure is a real layout fault on the Mac (a button pushed out of the bar), fixing it may be a visible change on the Mac and then needs its own ticket and your pick.

## Visual change

No
