# docket-lqi.11 — scoped launcher fixture

Commit `e91398bdb2edcf4a5a8da6e17323e31625bb9fa1`, clean worktree. Test code only. No Mac access, windows, child terminals or push.

The scoped launcher test from #292 faked coordinator-start but not the independent desktop check. It now uses the existing isolated runner with scratch HOME, PATH and a recording `herdr-app`. The fake only accepts `status`. A marker verifies that start and resume did not probe the desktop but pinned focus did on the Mac path. The original launcher argument and address assertions remain.

## Evidence and review

- Reproduced GitHub 49986627857 on Linux by temporarily selecting the Mac path and running the old test with a scratch HOME and `/usr/bin` PATH. Exact failure at `start.rs:555:14`: `Herdr app unavailable. Check the terminal in Herdr.`
- With the same Mac selector and warnings denied, the fixed scoped launcher, coordinator_controls and mac_focus_is_independent tests passed 3/3. Restored the host selector before the gate.
- Standards: separated desktop fixture setup from the client script to stay within the function length limit. `git diff f8a6ea1a...HEAD --check` clean. Main `docket check` valid, zero errors, four warnings.
- Spec and risk: no production changes. The test runs in a subprocess, so it does not change PATH for concurrent tests. The status marker proves the fake ran on the forced Mac path. No open finding.
- Remaining: coordinator to rerun Mac CI. Focused display-free check if needed: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 cargo test --locked -p docket-window --lib -- scoped_window_launcher_uses_interactive_start_resume_and_pinned_focus input_tests::wake::coordinator_controls mac_focus_is_independent` (expect 3 passed, 0 failed).

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0 on Linux, including all three tests. Log `/tmp/docket-lqi11-r6-gate.log`. Missing evidence/recommendation warnings are CLI fixture output.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (1068 tests, 0 expectations)
Ran 10 tests in 0.241s
OK
Ran 23 tests in 0.004s
OK
```
