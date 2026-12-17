## Summary

Tickets: docket-lqi.27

Design: None: nothing a user sees changes.

Pull requests no longer start GitHub's hosted macOS build. The same steps run on work_mac from the checkout, as the owner asked ("we shouldn't be using that, we have a mac right here"; removal approved in docket-q-275ff033294fa721).

```diff
-.github/workflows/macos.yml        hosted runner on every pull request into main
+scripts/mac/check.sh [--full]      same 17 commands and Metal fallback, warnings denied,
+                                   pass/fail per step; exit 0 pass, 1 failed, 2 bad arguments
 docs/specs/macos.md, mac-routine.md   point at the local check
```

## Evidence

- Step-by-step comparison with the old workflow at 1f3b796e: Rust/Xcode/Metal probes, both CLI builds and ticket reads, workspace test compile, platform tests, and with `--full` the core, CLI and window suites. `CARGO_BUILD_WARNINGS=deny` in both modes.
- `scripts/mac/test_check.py`: five fake-command tests on Linux (pass, and failures in Metal, build, platform and core); dependent steps skip after a failure, requested suites still run.
- `scripts/gate.sh` exited 0. No workflow files remain under `.github/workflows` for macOS; Linux CI unchanged.
- Not run yet on a Mac: work_mac's docket session runs `scripts/mac/check.sh --full` on this head before merge.

## Merge Danger

**Door:** two-way

**Blast Radius:** CI

Mac regressions are caught only when the work_mac check runs, which the Mac routine requires for Mac-specific changes.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
