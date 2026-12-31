# docket-uba.13 — wake tests on the Board

`test/docket-uba.13-wake-tests` at `611d69784`, with `feat/docket-uba.7-board-only` through `f0f5a515c` and the sibling's hold-fixture fixes (`e929e3c53`) merged in. My commits change only `crates/docket-window/src/input_tests/wake.rs` and `wake/`. Nothing to install or try in the live window.

Run `nice -n 19 cargo test --locked -p docket-window --lib input_tests::wake` with `CARGO_BUILD_JOBS=4`, a private target directory, and private XDG homes. On the assigned base: **74 passed, 116 failed**. On `611d69784`: **142 passed, 0 failed, 0 ignored** (`/var/tmp/docket-uba.13.ktvJiC/final.log`). The run covers saved Board moves, slot details and cross-project grants, Questions and failed-answer retry, Steps and receipts, exact pull approval and send-back, watched checkout isolation, coordinator controls, and Graph history and navigation. It also verifies the production fixes for the List chooser and Graph Finished category, which failed before those fixes were merged.

Changed-file rustfmt, `git diff --check`, and the installed `~/.cargo/bin/docket` commit hook passed. Window Clippy found no wake diagnostics; on the imported sibling checkpoint it still fails at `input_tests/saved_board.rs:199` and reports warnings outside wake. Sent that to docket-uba.14. The combined full suite and gate remain for the coordinator. No push or ticket status change. The earlier board-build check against the linked worktree was the likely source of the main-checkout cutover incident already reported to the coordinator. Subsequent ticket checks and commit hooks used only the installed binary and private XDG homes.

## Deleted tests and their retired controls

Names below are relative to `input_tests::wake`. Six renamed or ported cases are not counted as deletions: the design question, approved pull, project parking compatibility, capacity and card navigation, and the two slot cases.

| Retired control or behavior | Deleted tests |
| --- | --- |
| Ready/Go wake delivery, retry and replay (including inherited Go, old reader Approve and batch Approve) | `building_during_retry`, `busy_then_free`, `catch_up_once`, `claimed_before_settling`, `dependency_closes`, `design_wake`, `epic`, `exhausted_then_success`, `filing_terminal`, `filing_terminal_builds_before_retry`, `filing_terminal_idle`, `filing_terminal_resumes_during_send`, `go_tab_retries_single_and_batch_while_another_checkout_is_open`, `go_tab_wakes_once`, `pickup_pull`, `queue`, `replaced_coordinator`, `replaced_during_retry`, `stale_claim_go`, `sync_closed`, `unreadable_pulls_at_merge_approval_do_not_wake_as_unclaimed`, `wayfinder_go_sends_no_ready_wake`, `withdrawn_during_retry`; `scoped::{offline_claim, offline_restart, ready_and_exit, mixed_ready_then_move, uncertain_is_not_retried_at_repo}`; `steps::outcome_precedes_settled_ready_notice` |
| New-ticket “needs your decision in Go” and replay | `mixed_filing_terminal`, `other_filing_terminal`, `new_decision_batch`; `scoped::{decision_backlog, offline_decisions, mixed_decisions}` |
| Work approvals pending rows, Approve all ready, and inherited approval labels/actions | `pending_go_clicks`, `go_tab_batch_only_marks_the_reviewed_waiting_set`, `go_wording_on_graph_and_reader` |
| Work approvals pickup/stalled groups and Go loading/empty/parked messages | `unreported_turn_on_go`, `stalled_go_group_and_status_follow_the_same_observation`; `slots::go_distinguishes_herdr_loading_empty_and_parked` |
| Legacy holds and Go pickup, including the old merge-notice suppression by a matching hold | `held_merge`, `pickup_edges` |
| Separate Backlog page: approve, restore, dates and their notices | `backlog_approval_refuses_an_unseen_edit`, `backlog_dates_only_when_recorded`; `backlog::{locked, unreachable}` |
| Triage Park, Close as stale, and Undo | `triage_undo_restores_work_without_replaying_a_message_grant` |

`reflow::row_reflow` keeps List and message rows. It drops only the Work approvals row, the proposal Show/Hide and Approve keyboard route, and the old request Undo rows. It no longer depends on `new_decisions::proposal::morning` or the old `list_sign` fixture.
