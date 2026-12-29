## Summary
Mac enrollment now records the real cargo behind a version manager's shim (found through `rustc --print sysroot`, no interactive shell) and refuses with a plain message if cargo or rustc cannot run under launchd's PATH. Scheduled builds put the recorded cargo's folder first on PATH, so cargo finds its own rustc. Enroll and `--check` now compare the alias with the pinned desktop's name ignoring case.

## Evidence
- New tests in `scripts/test_enrollment.py` failed before the fix (5 failures, 1 error) and pass after: asdf-style shims that need an `asdf` missing from launchd's PATH record `toolchain/bin/cargo`; a cargo that fails under that PATH is refused with the message; the build PATH puts the toolchain first; alias `Desktop` against `desktop` is refused.
- Rollout fixtures in `scripts/updater_checks.py` needed a `--version` answer, a fake rustc and the new build PATH. All 51 pass.
- Final gate at HEAD a5a0584f: `closeout.py gate docket-e7x.10 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` → `gates fix/docket-e7x.10-asdf-cargo: ok`.
- Not verified: real asdf on work_mac. The ticket's owner step (update main, revoke, enroll as `work_mac`) still applies.

## Merge Danger
Medium. The updater builds unattended and this changes which cargo it runs and its PATH.
- `scripts/enrollment.py`, `scripts/bootstrap`, `scripts/updater.py` are protected paths.
- A cargo that already runs under launchd's PATH is kept as is; the sysroot cargo replaces it only if it does not.
- A Mac enrollment whose rustc is not beside cargo and not on launchd's PATH is now refused.
- Existing enrollments are unchanged until revoked and re-enrolled.
- `scripts/updater_schedule.py` was not touched.

## Review notes
- Standards: no new abstraction beyond three small helpers (`toolchain_path`, `runs`, `resolve_toolchain`). No shell files edited.
- Spec: all three "how to check" automated items are covered. The rustc-only-via-shim case is covered by the shim fixture, where the recorded cargo's folder holds the real rustc.
- Risk: fixed a first draft that always replaced cargo with the sysroot one, which broke the fixture-cargo rollout tests. Open: a toolchain whose sysroot lacks `bin/cargo` is refused, not guessed.
- Discovered work: none.
