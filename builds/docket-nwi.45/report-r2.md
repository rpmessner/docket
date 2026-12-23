# docket-nwi.45 — Merge round 2

Merged cached `origin/main` (`5889f43d33f72a11ad833d470eb1ac6b0df89290`) into `fix/docket-nwi.45-after-pick-kind` at `09d480a89a7a7c67e3faaf02fe3b27c127a826f6`. The worktree is clean. Nothing was pushed.

## Conflict resolutions

- `crates/docket-core/src/slots/reading.rs`: kept main’s build-attempt replay, `held_by` projection, and retry of a stopped initial job with no terminal or report. First joins still choose the right job kind, and a queued design wait refreshes to `after_pick` after grant revalidation and before ranking. The stopped-job retry does not requeue an approved design round after its terminal closes; that case still needs `slot ask … after_pick`.
- `crates/docket-cli/tests/slots.rs`: retained main’s `Waiting` shape (`project`, `job`, optional `place` and `ahead`, and `held_by`) and its `files: Option<Vec<ForgeFile>>` fixture with `path` and `change_type`. The design tests use the shared `job` field. Extended the active-grant test to close the old terminal and check that the explicit ask is still required.

No wire-format changes beyond the fields already on main. `ready --go` agrees on the pickup; capacity and wait history report the job kind.

## Evidence

- The original stale-wait test failed before the fix with `design_round` instead of `after_pick` (round 1). In this round, disabling the stopped-design retry guard made the expanded CLI regression fail with an unexpected `after_pick` grant after the terminal closed (terminal `t73p`). Restoring the guard made it pass.
- With `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`, `cargo fmt --all --check` passed; `cargo test -p docket-cli --no-default-features --locked --test slots --test stalled` passed 92 slot and 33 stalled tests; `cargo test -p docket-core --locked collision` passed 15 matching tests. All had zero failures.
- The standalone exhaustive collision command passed all 14 tests in 190 s. The widest search explored 414,018 states and 2,741,431 steps (terminal `t73q`).
- `docket check` in the main checkout returned `valid: true`, zero errors, and 26 existing warnings.

## Review notes

- **Standards — ready.** Reviewed against the brief’s pinned base `f8e364126ac4675e58befc9342632ba623d49a88`, separating inherited main changes at `HEAD^2`. The resolution routes retry through the existing lifecycle; the wait refresh changes the job payload, not the lifecycle state. No new lint suppressions. `git diff --check HEAD^2...HEAD` passed; whitespace in main’s pre-existing `builds/docket-p9m.19.15/report.md` was left alone.
- **Spec — ready.** The CLI fixtures cover an unpicked wait, its approval and replay as `after_pick`, the eventual grant, and preservation of active and running design kinds. Main’s rebuild, retry, records-footprint, and collision-wait tests also passed. No browser or visual check was in scope.
- **Risk — ready.** The key safety check is that the old design round cannot silently queue a replacement from a stopped record. The real CLI regression failed with the guard removed and passed with it restored. Separate CLI reads also replay the refreshed wait without duplicating its journal entries. The collision model does not explore design rounds; the CLI fixtures supply that coverage. `verify-slots` was read from the separate nwi.15 branch, but not run because the model is not on the merged head. No Critical or Important findings remain.

## Final gate

From the main checkout, ran once in Herdr terminal `t73y`:

```sh
cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.45 --gate-timeout 3300 --gate 'env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 timeout 900 bash .agents/skills/verify-collisions/verify-collisions.sh' --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Exit 0:

```text
check_gate docket-nwi.45: ok
gates fix/docket-nwi.45-after-pick-kind: ok
```

`builds/docket-nwi.45/gates.json` records both commands in order with exit 0 for HEAD `09d480a89a7a7c67e3faaf02fe3b27c127a826f6`. No build work remains. No preview or child agent sessions started. Command terminals `t73n`, `t73p`, `t73q`, and `t73y` all exited.
