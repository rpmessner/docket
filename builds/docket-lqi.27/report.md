## Summary

346395ed9062e4a396d1e7748a55b18d15efa1a2 removes `.github/workflows/macos.yml`. The work_mac Docket session now runs `scripts/mac/check.sh --full` on the requested head and reports each result. Updated M16 and the Mac routine. Linux gate unchanged. Owner approval for the protected deletion: docket-q-275ff033294fa721.

## Evidence

`git ls-tree -r HEAD .github/workflows` returned no entries. Compared the 17 normal commands and conditional download against 1f3b796e. Both modes retain `CARGO_BUILD_WARNINGS=deny`.

| Hosted workflow | Local checkout |
|---|---|
| actions/checkout | Session verifies the requested SHA before running |
| Rust, Xcode and Metal | Same stable update/default, version and SDK probes, Metal download on failure, recheck and metallib lookup |
| Window build and ticket read | Same locked docket-cli build and `target/debug/docket show docket-lqi` |
| CLI-only build and read | Same no-default-features build and ticket read under target/cli |
| Compile workspace tests | Same locked workspace test with --no-run |
| Platform tests | Same docket-platform tests with window |
| full: core | --full: docket-core |
| full: CLI | --full: docket-cli without default features under target/cli |
| full: window | --full: docket-window |

`bash -n` passed. Five fake-command tests passed on Linux, including failures in Metal, build, platform and core. Default failures skip dependent steps; all requested extra suites still run. Success exits 0, failed checks 1, invalid arguments 2. Main checkout `docket check` valid, no errors, unrelated claim warnings.

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0. Final output (abridged):

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
text guard ok (1071 tests, 0 expectations)
Ran 10 tests in 0.239s
OK
Ran 28 tests in 0.063s
OK
```

## Merge Danger

No automatic Mac signal remains. Before merge request the exact-head work_mac check and require eight passes. Isolate RUSTUP_HOME and confirm permission for the conditional Xcode component download as documented. No Mac or live GitHub run attempted. No scratch sessions started.

## Review notes

Reviewed 1f3b796e262759a8baf5c5fbc0f505fea23f9df2...346395ed in this session.

- Standards: no actionable findings. ShellCheck SC2329 reports three indirectly invoked functions as unused; the fake command traces confirm `step` calls all three. Diff whitespace check clean.
- Spec: no gaps found against docket-lqi.27. The checkout replaces the hosted checkout action, not a build step. Both paths and failure ordering verified.
- Risk: no other workflow or Linux gate changed. Local toolchain writes and the loss of automatic coverage are the remaining risks above. Hosted branch protection settings and real Mac behavior unverified.
