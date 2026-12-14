## Summary

The window test `gh_failures_are_bounded_and_redacted` no longer races the scheduler. Its fixture had 300 ms to answer, so on a busy machine it reported `GitHub timed out` where the test expects `Sign in with gh auth login`, and a gate could fail for no reason.

```diff
 pulls/tests.rs
-  one shared 300 ms budget; a sleeping stub stands in for "slow"
+  each case passes its own deadline through fetch's existing timeout argument
+    Duration::MAX   the sign-in and redaction cases: the stub may take as long as it likes
+    Duration::ZERO  the timeout case, on the same stub
```

Only `crates/docket-window/src/pulls/tests.rs` changes (13 lines added, 7 removed). No production code changes.

## Evidence

Nothing for the owner to try: a test-only change.

- **Before:** with the shared budget set to zero, the test fails without any load, at `pulls/tests.rs:338`: `left: Some("GitHub timed out")`, `right: Some("Sign in with gh auth login")`.
  **After:** with the sign-in stub held for 3 s, the test passes in 3.02 s.
- Still catches real breakage: making `fetch` ignore its deadline fails the test, and returning the unredacted message fails it.
- Gate: `scripts/gate.sh` exits 0 on this branch, which contains the integration tip (re-run by the coordinator).

**Not verified:**
- Other timing-dependent tests exist and are not touched (`crates/docket-cli/tests/graph.rs` asserts a two-second bound around a fake `hc`).
- The build found a production issue outside its scope: a finished sign-in failure can be reported as a timeout if the reader is held up past 12 s (`crates/docket-platform/src/checkout.rs`). Filed separately.

## Merge Danger

**Door:** two-way

**Blast Radius:** none

Test-only.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
