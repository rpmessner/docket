# docket-uba.15 — CLI tests on the saved Board

Branch `test/docket-uba.15-cli-tests` at `bcae9c14b`, with board head `cd9d235c5` merged. The branch's own diff is limited to `crates/docket-cli/tests/`. Nothing was pushed, installed, or run against the owner's Board.

Fixtures now save Board moves and assert `ready --json`, `capacity --json`, saved card state and the live diagnostics. The tests still exercise exact-head approvals, linked Steps, terminal stops and usage limits, scope ownership, unreported work and research send-back, migration, and slot admission/release. `new --owner-request` checks attribution and time, an omitted quote and Go record, Backlog, empty Ready and no grant. The no-op edit checks that a handwritten header survives, and a real edit still writes.

## Verification

The split baseline was red; a fresh focused baseline also reproduced failures in `steps`, `stalled`, `ticket_state`, `work_approval`, and `write`. The owner-request and no-op cases went green after merging the production fixes `0f6c8cc8` and `f0f5a515`.

On `bcae9c14b`, `cargo test --locked -p docket-cli --no-default-features --no-fail-fast` with explicit `--test` targets passed **425 tests**: 253 across the 15 affected targets (including the `commands.py` contract runner), 130 in `slots` and 42 in `connect`. The separate try command below passed 14 tests. Final focused Clippy with `-D warnings`, scoped Rust formatting and `git diff --check` passed. `~/.cargo/bin/docket check --json` returned valid with no errors (existing ticket/liveness advisories). Logs: `/var/tmp/docket-uba.15.MDECcG/{final-tests,try,final-clippy}.log`.

To try: in this worktree, with private XDG homes and a private target directory, run `cargo test --locked -p docket-cli --no-default-features --test work_approval --test board_waits`; owner-request filing stays in Backlog and a linked wait clears only after its Step is resolved. No UI change. The combined branch's full gate is for the coordinator.

## Deleted tests and retired controls

| File | Deleted tests | Retired control |
| --- | --- | --- |
| `write.rs` | `triage_undo_preserves_noncanonical_bytes_and_refuses_later_edits` | Triage “still wanted” receipt and undo |
| `write.rs` | `triage_list_keeps_deferred_last_even_after_an_owner_note`; `triage_is_owner_only_and_updates_the_idle_list` | Triage idle/Backlog lists and still-wanted, park, bring-back and close-stale actions |
| `write.rs` | `cli_shows_one_decision_and_never_parks_over_an_owner_mark` | Direct and inherited Go, and Triage park/bring-back precedence |
| `write.rs` | `bring_back_epic_names_changed_members_and_leaves_independent_parks_alone` | Batch Triage park/bring-back-epic |
| `write.rs` | `go_requires_owner_and_close_revokes_it` | Go/Go clear, its owner flag, and the `ready --go` projection. Saved close and reopen are covered separately. |
| `work_approval.rs` | `request_undo_rechecks_and_keeps_history_under_an_epic`; `reader_restore_after_a_request_is_a_separate_owner_grant` | Owner-request Go undo/history and reader restore to Go. The live provenance-only filing is tested. |
| `steps.rs` | `instruction_hold_checks_the_id_and_round_trips_without_a_step` | `hold`/`release` with a merely syntactic `instruction:` target. Binding Stop migration and resume are still covered. |
| `steps.rs` | `a_step_filed_over_an_owner_hold_replaces_it`; `a_new_ask_replaces_the_owner_hold` | Replacing synthetic owner Holds. Real linked Steps/Questions and one-ask refusal remain tested. |
| `ticket_state.rs` | `holds_group_by_known_machine_without_changing_tracked_files`; `blocked_json_groups_chains_cycles_and_dates_without_a_planning_state` | `hold` machine/date modes and the old grouped Blocked report. Saved waits, cross-project blockers/cycles and migration are still tested. |
| `stalled.rs` | `parking_preserves_live_build_and_restores_queue` | Project `park`/`unpark` and parked coordinator routing |
| `stalled.rs` | `parked_repo_hold_refuses_an_unregistered_checkout`; `parked_repo_hold_refuses_a_project_that_is_not_parked`; `parked_repo_hold_is_persisted_as_a_coordinator_wait`; `parked_repo_hold_does_not_age_into_a_stale_hold`; `parked_repo_hold_signals_resume_after_unpark_without_releasing`; `parked_repo_hold_does_not_signal_resume_on_an_inconclusive_read`; `parked_repo_hold_keeps_duplicate_ask_diagnostics` | `hold --waits-on parked-repo:…`, its resume/stale/duplicate diagnostics and `hold --list` |
| `stalled.rs` | `aged_rescope_reports_the_reason_only_at_the_root`; `owner_hold_beside_pull_requires_known_terminal_absence` | Timed stale rescope/owner Hold projections and duplicate pull-as-ask notice |
| `stalled.rs` | `request_wait_ready_building_and_undo` | Owner-request Go grace period and withdrawal. Provenance-only filing and real terminal diagnostics are covered separately. |

Removed `fixtures/unscoped-ready.json` and `fixtures/unscoped-stalled.json`, which pinned Go-era rows. The scoped test now checks real Ready rows, one terminal observation per scoped read, and the scoped subset of actual slot waits. Ported mixed tests rather than deleting them; only their obsolete assertions were dropped (including Go cleanup flags, `column preview`, and old pickup fields).
