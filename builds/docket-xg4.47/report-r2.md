## Summary

```text
Stalled footer button
  Label fits at 1198 dark and 658 light.
  Button disappears when the live build read fails.
  An unreadable question leaves the count at 4, not 5.
```

Tickets: docket-xg4.47

Merged cached `origin/main` at `9da5efc5811d919e5dd25fa582dfe23b8ec46847`. The merge head is `a3d09dec38a1e792b4f72871e790b51129e545a3`. The test commit is unchanged.

## Evidence

The focused tests passed on the merge head. Each command returned 0:

```sh
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-window --locked input_tests::footer_scope::
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-window --locked input_tests::stalled_display::
```

`footer_scope`: 4 passed. `stalled_display`: 7 passed. In [round 1](report.md), the button height mutation put the label outside its bounds, keeping the failed read's old state left the button visible, and counting the unreadable question produced `5 stalled`. Each mutation failed its test and was restored before commit.

The final gate command returned 0:

```sh
cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.47 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

```text
check_gate docket-xg4.47: ok
gates test/docket-xg4.47-stalled-checks: ok
```

`gates.json` records exit 0 for `scripts/gate.sh` with the above prefix at `a3d09dec38a1e792b4f72871e790b51129e545a3`. The worktree is clean. There is no product change to try or capture.

## Merge Danger

**Door:** Two-way.

**Blast Radius:** Tests.

## Review notes

- Standards: No findings. `git range-diff` shows the same reviewed test patch, and `git diff --check origin/main...HEAD` passed. No test helpers, product hooks, or lint exceptions were added.
- Spec: No findings. Only the two window test files differ from the merged main tip. The 11 focused tests and full gate passed. No live window check was required.
- Risk: Not triggered. The patch changes no persistence, wire format, public API, shared config, or concurrency.
- Herdr command terminals `t70x` and `t70y` both exited. No child agents or previews started. Nothing was pushed.
