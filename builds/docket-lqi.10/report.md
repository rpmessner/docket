# docket-lqi.10 — Read pulls from a desktop launch

Commit `b60fe5d53f12e9bac0f3aba71204205fb64dafe6` on `feat/docket-lqi.10-mac-pulls`. Clean worktree. No push, PR, Mac access, scratch terminals or windows.

On macOS, Git and gh commands for pull reads now preserve inherited search order, deduplicate directories and append missing `/opt/homebrew/bin` and `/usr/local/bin`. An unset PATH starts with `/usr/bin:/bin:/usr/sbin:/sbin`. No shell startup or parent environment changes. Documented in M9. The existing remote selection, time and output budgets, error messages and refresh rules remain in place.

## Evidence

The fake Dock test failed with `NotFound` before the fallback and passed afterward. Five checkout tests and eleven focused pull tests passed on Linux. A second run with the stripped test runner below passed 5 platform and 2 window tests (the third window test is macOS-only). Fake Git absent → no remote; fake Git installed in the fallback → tracked upstream. Real Git tests cover origin and upstream. Missing gh → `gh not installed`; exit 4 → `Sign in with gh auth login`; 17 MiB → `gh response too large`; 10-second sleep under a 100 ms budget → `GitHub timed out`. These are errors, not successful empty lists.

`docket check` in the main checkout returned valid, no errors, unrelated claimed/nothing-running warnings. The first gate rejected `std::fs::write` in fixtures. Replaced both with a shared exclusive-create stub. Final `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0. Final checks:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (1030 tests, 0 expectations)
Ran 10 tests in 0.280s
OK
Ran 23 tests in 0.005s
OK
```

## Review notes

Against `77056ae8f48a9d3f01ead852116f563c9a156277`, in session.

- Standards: fixture write issue fixed above. Platform lookup stays in docket-platform; no new lifecycle or lint exceptions. No open findings.
- Spec: no open code findings. Existing `No remote` remains the missing-Git state. Timeouts exercise a positive deadline. Native verification remains with the coordinator; Herdr routing is slice J.
- Risk: the new command constructor is shared by window and CLI forge reads. It changes only the child, not generic checkout execution. Search order and explicit test overrides matter to avoid contacting a real gh. Executed `mac_search_preserves_precedence_and_defaults_only_when_unset ... ok`, `dock_finds_gh_outside_the_inherited_path ... ok`, `gh_failures_are_bounded_and_redacted ... ok` with a stripped runner. No wire, persistence or concurrency changes. Native process lookup not verified here.

## Remaining Mac checks

From a Mac checkout containing this commit with Rust and Xcode ready, run in one shell. No real project, credentials, window or owner action needed. The first invocation uses the shell environment. The second strips PATH for the test executables only, not Cargo or the compiler.

```sh
host=$(rustc -vV | awk '/^host:/ {print $2}')
check_pulls() {
  nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 cargo "$@" test --locked --lib -p docket-window -p docket-platform -- checkout::tests:: pulls::tests::tracked_remote_then_origin_or_missing pulls::tests::gh_failures_are_bounded_and_redacted pulls::tests::pull_list_command_includes_both_homebrew_locations
}
check_pulls
check_pulls --config "target.$host.runner=[\"/usr/bin/env\",\"PATH=/usr/bin:/bin:/usr/sbin:/sbin\"]"
```

Both should print `test result: ok. 5 passed; 0 failed` for docket-platform and `test result: ok. 3 passed; 0 failed` for docket-window, including `pull_list_command_includes_both_homebrew_locations ... ok`. These are display-free reader checks, not a live Dock or authenticated GitHub run.
