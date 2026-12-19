## Summary

The hosted Mac job now runs tests, not only compiles them. Failures do not block yet: this is the first half of docket-lqi.20 (you approved the workflow change in docket-q-e4bb744743429f03). Also fixes the core crate, which stopped building on its own after today's merges.

```diff
 .github/workflows/macos.yml
   build   (unchanged: build the window and the CLI, compile every test)
+  tests   (continue-on-error: reported, not required)
+    Core tests                    cargo test --locked -p docket-core
+    Platform tests                cargo test --locked -p docket-platform --features window
+    CLI tests without the window  cargo test --locked -p docket-cli --no-default-features
+    Window tests (offscreen)      cargo test --locked -p docket-window

 crates/docket-core/Cargo.toml
-  docket-platform = { path = "../docket-platform" }
+  docket-platform = { path = "../docket-platform", features = ["client"] }
```

The `client` feature is not a new dependency: remote coordinator launches (docket-4bo.13) call code behind it, and only the whole-workspace build happened to switch it on. `cargo test -p docket-core` alone did not compile, which is exactly what the Mac job runs. `Cargo.lock` is unchanged.

## Evidence

Nothing to try by hand; the result is the hosted run.

- **Before:** hosted Mac runs compiled tests and ran none. `cargo check -p docket-core` on the integration tip: `unresolved import docket_platform::checkout`.
  **After:** hosted run 49444528539 at `e7bdee1`, first real Mac test results:

| Suite | Result on macos-15 |
| --- | --- |
| Core | pass (94 tests in 9 binaries) |
| Platform, window feature | pass (7 tests) |
| CLI without the window | **fail**: 7 of 18 in `documents` (path comparisons; the Mac temp folder is a symlink) |
| Window, offscreen | **fail**: 323 tests (the Mac text system must start on the main thread) |

- These failures are the point: they are what the parked Mac slices fix (headless fixtures docket-lqi.19 for the window suite; paths and folders docket-lqi.3 and docket-lqi.7). After this merges, each parked slice merges the tip and shows its own results here before its pull request opens.
- Linux gate: `scripts/gate.sh` exits 0 at this head.

**Not verified:**
- The job is not required. Making failures block is the second half of docket-lqi.20, once the suites are green on the Mac.
- No test here draws to a real screen; that stays a hand check on work_mac.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

A Mac job that reports failures appears on every pull request (red, not blocking); core gains a feature flag it already needed.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
