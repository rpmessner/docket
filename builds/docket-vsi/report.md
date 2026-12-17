## Summary

`docket-vsi` · `feat/docket-vsi-mac-warning` · `d042d9a99597a91def5f88fc333402c7218f4b61`

- `unavailable.rs`: import `Path` only alongside `File` on non-Mac targets. macOS uses neither fallback.
- `macos.yml`: set `CARGO_BUILD_WARNINGS: deny` on the Mac job for both builds and all test steps, matching the Linux Clippy gate. Owner approval: `docket-q-cc3effa9b2e14b82`.

## Evidence

- `cargo check --target aarch64-apple-darwin -p docket-platform --locked` passed before the fix because it skips the window feature. To exercise the affected file on Linux, I compiled the actual module in an isolated Cargo crate with stub `App` and `Notification` types, using the workflow's parsed warning setting and the Darwin target. Before: `unused import: path::Path`, `warnings are denied by build.warnings configuration`, exit 101. After: `Finished dev profile`, exit 0. Removed the probe.
- `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0 in terminal `t2d5` (finished). All three `unavailable` tests passed. Final output:

```text
text guard ok (1026 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.381s

OK
.......................
----------------------------------------------------------------------
Ran 23 tests in 0.007s

OK
```

- `git diff --check` passed; worktree clean. Main checkout `docket check`: valid, no errors, unrelated claimed-ticket warnings. No user-facing change to try.

## Merge Danger

**Door:** Two-way. **Blast Radius:** macOS CI. New Rust lint warnings in local packages will fail the job. No runtime behavior changes.

## Review notes

Reviewed against `77056ae8f48a9d3f01ead852116f563c9a156277`.

- Standards: no findings. The import matches its callers' existing cfg. No lint suppression.
- Spec: no findings in the diff. Both PR and manual runs inherit warning denial. Native workspace verification remains pending.
- Risk: no findings. The before/after Cargo probe demonstrated the job setting rejects the regression but accepts the fixed module. Linux fallback tests passed. No API, persistence, wire or concurrency changes.

### Remaining verification

After publication, coordinator: `gh workflow run macos.yml --ref feat/docket-vsi-mac-warning -f full=true` should dispatch the workflow. Check that the run for this SHA succeeds, including both builds, workspace test compilation and all suites, with no Rust compile warnings.

Mac coordinator commands at this SHA, from the checkout root (no window or owner step):

```sh
CARGO_BUILD_WARNINGS=deny cargo build --locked --workspace
CARGO_BUILD_WARNINGS=deny cargo build --locked -p docket-cli --no-default-features --target-dir target/cli
CARGO_BUILD_WARNINGS=deny cargo test --workspace --locked --no-run
CARGO_BUILD_WARNINGS=deny cargo test --locked -p docket-platform --features window
```

Expect both builds to print `Finished dev profile`, test compilation to print `Finished test profile` and list executables, and platform tests to print `test result: ok` with 0 failed. All four should exit 0 without compiler warnings. I did not run the hosted workflow or operate a Mac.
