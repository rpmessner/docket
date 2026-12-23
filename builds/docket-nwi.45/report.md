# docket-nwi.45 — Design-pick slot waits

An existing `design_round` wait now becomes `after_pick` when the slot read sees an approved design pick. The reader journals the new kind before ranking, so replay, the wait and the eventual grant agree. An active design grant or running turn retains its kind. A stopped design build still needs `slot ask … after_pick`. An approved pick with no earlier slot job or build still joins as `new`.

Changed `crates/docket-core/src/slots/reading.rs`, `crates/docket-cli/src/output.rs`, `crates/docket-cli/src/slots.rs` (coordinator-approved scope), and `crates/docket-cli/tests/slots.rs`. No wire-format change. `notice.rs` already names `AfterPick` “build after pick”; no edit needed.

## Evidence

- **Red:** `cargo test -p docket-cli --no-default-features --locked --test slots a_waiting_design_round_changes_to_the_build_after_its_pick` failed on the original reader: left `(apple-sam, design_round)`, expected `(apple-sam, after_pick)`.
- **Green:** `cargo test -p docket-cli --no-default-features --locked --test slots` passed 70 tests. The regression uses an actual design report and owner answer in a scratch repo. It verifies that capacity reports `after_pick`, journal replay retains it without duplicate records, the grant is `after_pick`, and `ready --go` agrees on waiting and granted pickup. The CLI already exposes the job kind in capacity, not in `ready --go`.
- `an_approved_pick_with_no_earlier_job_joins_as_new_work` pins the direct-pick boundary. `an_approved_pick_does_not_rekind_a_live_design_grant_or_autojoin_after_it_stops` pins grant identity, running kind and explicit ask after stop. The regression also checks `design_round` before the pick.
- `docket check` in the ticket checkout returned `valid: true`, zero errors, and existing ticket warnings.

## Review notes

- **Standards — ready.** No open findings. Observation and revalidation still own lifecycle transitions; the refresh only changes the payload of a waiting record. The first workspace run flagged an enum wildcard and a nonminimal predicate; both were corrected. Focused Clippy with warnings denied and the repeated full gate passed.
- **Spec — ready.** Only the existing design wait is refreshed to `after_pick`. The three CLI fixtures cover the stale wait, fresh first join, and active/stopped design cases. No visual changes or browser checks.
- **Risk — ready.** The refresh runs after active grant observation/revalidation and before ranking. It reuses existing history events and the existing `after_pick` wire value. The real CLI test confirms a separate process replays the new wait, does not append a second refresh, and can grant the same kind later. The exhaustive collision check passed; its model does not cover design rounds. `verify-slots` is not present on the pinned base; per coordinator direction it was not run or merged from its unmerged branch.

## Commits and final gates

- `2c01c9d882547d53e3ae6755f46392390f953a81` — Refresh design waits after an approved pick.
- `7042ea8cef0077b18826270193cef012c90718d6` — Use lint-clean predicates; final clean HEAD.
- `git merge --no-edit origin/main` reported `Already up to date` at `f8e364126ac4675e58befc9342632ba623d49a88`; that same cached tip is recorded in `gates.json`.

From `~/dev/utils/docket`, ran:

```sh
timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.45 --gate-timeout 7200 --gate 'env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 timeout 900 bash .agents/skills/verify-collisions/verify-collisions.sh' --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Final output (terminal `t6pt`, exit 0):

```text
check_gate docket-nwi.45: ok
gates fix/docket-nwi.45-after-pick-kind: ok
```

`~/dev/utils/docket/builds/docket-nwi.45/gates.json` records both commands in order at `7042ea8cef0077b18826270193cef012c90718d6`, each exit 0. The first run’s Clippy failure remains in `gate-fail-1.log` for the superseded head.

No remaining build work. No child agent sessions or preview. Command terminals `t6my`, `t6n5`, `t6nd`, `t6nj`, `t6nm`, `t6ps`, and `t6pt` all exited. Nothing pushed or opened.
