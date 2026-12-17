# docket-hkf

Commit `639def1781ae0e9b2d95620927fc8389afa289b6` on `fix/docket-hkf-text-file-busy`. Clean worktree. No product changes.

`tests/tests/coordinators.rs::script` held a writable file through chmod. It dropped the handle before the warm-up launch, but a concurrent fork could inherit it. Renaming alone would preserve that busy inode. In `crates/docket-cli/tests/executable/mod.rs`, only a short-lived child opens the staged script for writing. The parent waits for success, syncs via a read-only handle, sets the original mode and renames in the same filesystem. All Rust CLI test hc, gh and coordinator-start script creations and rewrites use this helper. No sleeps or retries.

## Evidence

Built with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 cargo test -p docket-cli --no-default-features --locked --test remote --no-run`. Ran the emitted binary 50 times sequentially with `nice -n 19 env RUST_TEST_THREADS=3`, all nine tests per run.

- Before: 2/50 failed. Runs 8 (global_coverage_does_not_grant_project_focus) and 18 (incomplete_history_is_not_absence) both hit errno 26 at coordinators.rs:34.
- After: 0/50 failed, then 0/50 again on final code (450/450 tests). Logs `/tmp/hkf-{before,after,final}-N.log`.
- `docket check` in main: valid, no errors; unrelated ticket warnings.

## Review notes

Against `81d862cccfc388fb61bb1e1334df4da7ceda5a4e`:

- Standards: first gate caught missing test-only cfg and debug path formatting. Fixed both and reran the full gate. No open findings.
- Spec: ready. All parallel Rust CLI script writers covered. Python command fixtures are written serially, and documents.rs hook text is not executed. Neither shares this race.
- Risk: ready. A separate fork probe held an inherited writer while the parent closed, synced and renamed: `[Errno 26] Text file busy`; after child exit: `exec OK`. The new writer is isolated from sibling forks. The actual remote loop and workspace tests exercise immediate launch and replacements. The exact inheriting PID in the original flake was not traced. No public API, config or persistent records changed.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0. Full output `/tmp/hkf-gate2.log`.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (989 tests, 0 expectations)
Ran 10 tests in 0.315s
OK
Ran 14 tests in 0.003s
OK
```

No remaining build work. No scratch terminals or windows started. Publication and ticket close-out remain with the coordinator.
