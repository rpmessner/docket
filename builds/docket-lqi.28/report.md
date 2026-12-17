## Summary

84acf817a5308e8ea1caf6ea0e60dca6b1680b93 warms each CLI and wake recorder at its final path before timed reads. The shared test installer runs `--warm-up`, which exits before preflight, recording or scripted replies. Removed the redundant coordinator `ls` warm-up. No product or check-script changes in this commit.

Per t1fx, fast-forwarded to 7610e467 and cherry-picked ab2f89be as c337188c to unblock the baseline board_lanes.rs compile errors. That prerequisite is published separately.

## Evidence

Linux, nice 19, three build jobs and three test threads. Temporarily inserted a first-launch-only sleep guarded by `mkdir "$0.cold"` immediately after the shebang (before the no-op). Removed the injection before gating.

- `cargo test --locked -p docket-cli --test remote --test stalled --no-fail-fast`, 500 ms vs 250 ms reads: remote 11 failed before, 27/27 passed after; stalled 6 failed before, 18/18 passed after.
- Both field cases are covered, not separate failures in this reproduction. `far_work::mark_remove_and_park` returned a changed selection; `build_turns_agree_across_commands` reported unknown build status at stalled.rs:858. Both passed with the delay after warming and in the clean gate. `assert_turn` replaces hc for every state even on one thread; each replacement now warms. The clean single-thread rerun also passed (1/1). Mac cause still needs confirmation.
- `cargo test --locked -p docket-window --lib -- wake::stale_claim_go wake::triage_stale_claim wake::claimed_before_settling`, 5.5 s vs pinned fixture's 5 s: stale_claim_go failed with `listing: Kind(TimedOut)` before (2/3 passed), 3/3 passed after.
- `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0. Remote 27/27, stalled 18/18, window 650/650. Final output: `advisories ok, bans ok, licenses ok, sources ok`; `text guard ok (1092 tests, 0 expectations)`; Python `Ran 10 tests ... OK`, `Ran 23 tests ... OK`. Main checkout `docket check`: valid, no errors, unrelated docket-tzs warning. No scratch terminals.

## Merge Danger

PR #309 was open at start and merged as 5bf12d9c during verification, after the integration fast-forward. Its new read budgets/retry are not in this gate. No overlapping files. Run the combined tip on work_mac through the coordinator: three consecutive ordinary `scripts/mac/check.sh --full` runs, including both field cases. Linux incremental launch overhead was not benchmarked separately.

## Review notes

Reviewed against 4f201419b89d234b02b7a77eb59abe580f2ff2c3, separating upstream #308 and the coordinator-supplied board prerequisite from the ticket diff.

- Standards: no findings. Both crates use a test-only module, with no cross-crate product dependency.
- Spec: no code gaps found. Injected delay red/green and Linux gate verified; Mac verification pending as above.
- Risk: no findings. The child-only writer and atomic rename avoid inheriting a writable descriptor in parallel tests. The warm-up waits for successful exit before any timed use. Recording assertions, including stale_claim_go's exact send, passed. No production persistence, wire, API or shared configuration change.
