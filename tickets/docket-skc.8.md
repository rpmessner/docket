---
id: docket-skc.8
title: "Remove legacy Go, legacy_hold, and legacy_merge compatibility layers after board cutover"
type: chore
status: open
priority: 2
parent: docket-skc
blocked_by: []
related: []
supersedes: []
discovered_from: null
labels: []
created: 2026-12-31
closed: null
close_reason: null
---

## For you
Removes pre-board-cutover compatibility code (`legacy_hold`, `GoMark`, `legacy_merge`, `legacy_answered_count`, `show_legacy_settings_bar`) from `docket-core` and `docket-window`.

## Why now
All configured repos have cut over to the plain kanban board, leaving `crates/docket-core/src/legacy_hold.rs`, `repository.rs` legacy admission maps, `docket-window/src/wake.rs` `legacy_merge`, and `view/panes.rs` `legacy_answered_count` as dead weight to carry through every refactor.

## Touches
- `crates/docket-core/src/legacy_hold.rs`, `crates/docket-core/src/repository.rs`, `crates/docket-core/src/repository/store/holds.rs`.
- `crates/docket-window/src/wake.rs`, `crates/docket-window/src/pulls.rs`, `crates/docket-window/src/view/panes.rs`, and `crates/docket-window/src/input_tests/topbar.rs`.

## Leaves alone
- Current board columns, pull-request approvals, and active ticket files.
- `docket-uba.17.7` (build limits) and `docket-uba.17.9` (check-ins/updater).

## How to check
- `scripts/gate.sh` passes.
- `docket check` passes across all configured repos.
- `rg "legacy_hold|legacy_merge|legacy_answered_count"` returns no hits.

## Risk or cost
Low to medium; verify no open ticket in any configured repo still relies on legacy hold files before deleting the reader.

## Visual change
No
