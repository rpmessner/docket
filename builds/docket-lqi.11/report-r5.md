# docket-lqi.11 — Mac notification visibility

Commit `f8a6ea1a1015b6f7498b8f3ac706a47b1d3a1e0b`, clean feature worktree. No pushes, Mac access, windows or child terminals.

`crates/docket-platform/src/notification/mac.rs:70` calls `unavailable::notify` when the process is not an installed app. Removing it on macOS would break that caller. Made the helper `pub(crate)` instead. In `notification.rs`, the public fallback now delegates to that helper under the original non-Linux, non-macOS condition. No notification behavior or error text changed.

## Evidence and review

- Standards: no warning suppression. A Linux rustc probe with the actual private `unavailable.rs` module, stand-in App and Notification types and an internal fallback call passed `-Dwarnings -Dunreachable_pub`.
- Spec: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 cargo test --locked -p docket-platform --features window --lib unavailable::tests` passed 3/3, including `missing_backend_never_reports_delivery`.
- Risk: preserved the public `notify` signature on unsupported systems, Linux test access and Mac unbundled refusal. No open finding. `git diff 16443dd9...HEAD --check` clean. Main checkout `docket check` valid, no errors, two warnings.
- Remaining: coordinator to rerun full Mac CI at this head. Expect no unreachable-public warning at `unavailable.rs:19` and `notification::mac::unbundled_test_binary_refuses_before_requesting_permission` to pass. This build did not run on macOS.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0 on Linux. Log `/tmp/docket-lqi11-r5-gate.log`. Missing evidence/recommendation warnings are CLI fixture output.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (1068 tests, 0 expectations)
Ran 10 tests in 0.240s
OK
Ran 23 tests in 0.004s
OK
```
