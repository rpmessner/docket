# docket-5h3 — integration after PR 198

Head: `0e92a931f3158ff3fadbebc1b2f01162aab40ed2` on `feat/docket-5h3-advisory-checks`. Merged `origin/feat/docket-dnc.37.3-split-desk` at `e5417fd8dc2801c02d07eea6a92f67d3efe69fec` into `a69b27fd4d00cff9766d32d93cfdd72ff725b53c`. Clean worktree; no push.

## Review

Only `crates/docket-window/src/wake.rs` conflicted. `live_route` resolves Advisory with the other pull events via `resolve_pull`. Proposal stays in the normal `resolve` arm, where RemovedGo can join it. `attempt_wake` skips parked advisory delivery without confirming it; parked proposals still reach the failure path. Proposal results go directly to `proposal_result` before the other receipt handlers. Both test sets retained. No approval, JSON or rendering changes in this resolution.

## Evidence and Try it

**Zero changed pixels** in all six after captures. Re-rendered both frames per case, applied the same scale and crops, and ran ImageMagick `compare -metric AE` against `evidence/<case>/after.png`: warn658 0, warn1198 0, both658 0, both1198 0, running658 0, running1198 0. Original evidence, mockup differences, Try it and live-verification limits in `report-r2.md` still apply. No scratch terminals or desktop windows.

## Verification

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 nice -n 19 scripts/gate.sh` exited 0. The three advisory tests and `input_tests::wake::backlog::{locked,unreachable}` passed. Final output:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (727 tests, 0 expectations)
Ran 10 tests in 0.240s
OK
```

`git diff HEAD^2 HEAD --check` clean; main-checkout `docket check` valid, no errors. PR 199 not included or tested. Publication remains with the coordinator.
