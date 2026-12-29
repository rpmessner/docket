# docket-nwi.45: Merge round 3

Resolved the conflicts with main `7a422b75ccd0770afece2a6110f3cbfde73ea1b8` in merge commit `c2b7c14a03ce9cb01cc72747680d53a2bae05c15`. The worktree is clean. Nothing was pushed.

- `crates/docket-core/src/slots/reading.rs`: kept the waiting-job refresh before ranking and main’s grant-lapse collection after ranking. Active grants and running turns keep their original job kind.
- `crates/docket-cli/tests/slots.rs`: kept both sets of regressions. The approval fixture shares its scratch Git origin helper with main’s question fixtures. No wire-format changes.

## Evidence

- Red (`t7f2`): with the waiting kind stuck on `design_round`, `a_waiting_design_round_changes_to_the_build_after_its_pick` failed on `design_round` versus `after_pick`.
- Green (`t7f5`): `cargo fmt --all --check` and `cargo test -p docket-cli --no-default-features --locked --test slots --test stalled`, both with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. All 99 slot and 33 stalled tests passed. Tests cover the wait, its replay without duplicate journal lines, the eventual grant, and agreement with `ready --go` on pickup. An approved ticket with no prior job still joins as `new`; a stopped design build still needs an explicit `slot ask … after_pick`.
- `docket check` in the main checkout: valid, 0 errors, 7 warnings. `git diff --check HEAD^2...HEAD` passed.

## Review notes

- **Standards: ready.** Reviewed against the brief’s `f8e364126ac4675e58befc9342632ba623d49a88`, isolating the ticket from imported changes with `HEAD^2...HEAD`. The refresh updates a waiting record’s job kind without introducing a lifecycle state or lint suppression.
- **Spec: ready.** Focused CLI tests cover the stale wait and preserve the active and stopped design behavior. Main’s tests also confirm that ordinary questions leave the queue alone and a pending design pick removes the wait. No visual check was in scope.
- **Risk: no ticket-specific findings.** A fresh capacity process replays the new journal kind without writing it twice, and the live design grant retains its kind through startup. The exhaustive collision check passed before the workspace gate began. Its model does not cover design rounds; the CLI tests do. `verify-slots` was read from `test/docket-nwi.15-verify-slots` but was not present or run on the merged head.

## Final gate

Ran once from `~/dev/utils/docket` in Herdr terminal `t7f8`, against `c2b7c14a03ce9cb01cc72747680d53a2bae05c15`:

```sh
timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.45 --gate-timeout 7200 --gate 'env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 timeout 900 bash .agents/skills/verify-collisions/verify-collisions.sh' --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

`check_gate docket-nwi.45: ok`. The first gate exited 0. The workspace gate passed format and Clippy, then exited 101 with the two window failures the coordinator confirmed on main:

```text
test input_tests::pull_buttons::fitted::pull_card_ends_one_padding_below_its_content ... FAILED
test input_tests::wake::send_back::send_back_reaches_local_coordinator_when_an_unrelated_terminal_exits ... FAILED
test result: FAILED. 1103 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out
```

Full log: `~/dev/utils/docket/builds/docket-nwi.45/gate-fail-2.log`. Later workspace gate steps did not run, and no passing receipt was written. Per the coordinator, both window tests were left untouched for `docket-p9m.25`; the remaining verification is a full gate after that fix lands.

No preview or child agents. The three command terminals (`t7f2`, `t7f5`, `t7f8`) all exited.
