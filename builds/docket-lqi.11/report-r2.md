# docket-lqi.11 — parallel step delivery fix

Commit `ae00f048b0c96ef90f4af3fff637667ed848744e` on `feat/docket-lqi.11-mac-routing`, clean worktree. No Mac access, pushes, windows or child terminals.

## Cause and fix

At 44902266 the window suite pins an absolute recording client before PATH lookup or Mac preflight. Neither could explain the original failure. `Notice::attempt` reads `herdr::snapshot()` for each delivery. One snapshot shared a 250 ms deadline across one fake ls and four fake gets. A timeout rejects the snapshot; route resolution then reports `Herdr is unavailable`. The Mac coordinator observed 3/3 isolated passes after the parallel failure. We cannot recover the original underlying I/O error, but a delayed recorder reproduced the same failure on Linux.

Only explicitly pinned recorder snapshots now get five seconds. Production stays at 250 ms. A new pinned mode exercises the production Mac status preflight on Linux using the same absolute fake as the subsequent operation. It never searches PATH. The regression delays one scoped list by 300 ms, verifies preflight and delay markers, then checks all five sends and their destinations after moves and build changes.

## Evidence

- Before the budget change, delaying the original fake gave `Invalid("Herdr is unavailable")` at `.attempt().unwrap()` (`/tmp/lqi11-delay.log`). With the new pinned Mac mode but old deadline, the direct test passed and `mac_step_after_move_with_slow_client` failed with the same error (`/tmp/lqi11-red.log`).
- After: the parallel command below passed 21/21 on Linux, including both step tests (`/tmp/lqi11-r2-window.log`). Full gate also passed both. `docket check` in main: valid, zero errors, seven unrelated warnings. `git diff 44902266...HEAD --check` clean.

## Review notes

- Standards: no lint exceptions or new lifecycle state. The test mode is immutable process configuration, not a retry. No open finding.
- Spec: delayed regression covers the same step outcomes and exercises the Mac preflight on Linux. Production timeouts and wake routing unchanged. No open finding.
- Risk: `OnceLock` rejects a changed path or policy. Both status and operation use the pinned absolute client; disabled and relative fixtures cannot reach a real client. No wire or persistence changes. Native parallel rerun outstanding.

## Mac coordinator — display-free rerun

The coordinator reported commands 1–4 passed at 44902266. Rerun command 5 at this head in the approved Mac checkout, no screenshots or real terminals:

```sh
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 cargo test --locked -p docket-window --lib -- input_tests::wake::scoped:: input_tests::wake::coordinator_controls machines::focus::paired::
```

Expected: exit 0, `21 passed; 0 failed`, including `step_after_move` and `mac_step_after_move_with_slow_client`.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0 on Linux. Log `/tmp/docket-lqi11-r2-gate.log`; missing evidence/recommendation warnings are CLI fixture output.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (1046 tests, 0 expectations)
Ran 10 tests in 0.311s
OK
Ran 23 tests in 0.006s
OK
```
