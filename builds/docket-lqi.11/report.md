# docket-lqi.11 — macOS routing

Branch `feat/docket-lqi.11-mac-routing`, clean at `449022665b9fbe91623c7cd9f2001877d21311e2`. No pushes, real Mac work, windows or child terminals. No ticket status changes.

- `5181e8b60d2a929a926a7ca9ea454c2fb52f9b8a` — macOS Herdr child lookup and core preflight, CLI isolation and fixtures.
- `449022665b9fbe91623c7cd9f2001877d21311e2` — separate desktop focus check, wake/Local tests, M9 lookup rule.

Per coordinator direction, `hc`, `herdr-app` and `coordinator-start` inherit PATH plus `$HOME/.local/bin`, `/opt/homebrew/bin`, `/usr/local/bin` on macOS. Launchers still prepend docket’s directory. No parent PATH or forge change. `hc server status --json` must report a nonzero pid within the caller’s deadline before the normal command. Explicit local and far focus check `herdr-app status` separately, using existing failure messages and transitions. No new UI or persisted state. Integration: reconcile `connection/start.rs` with fk5 (only `run_launcher` and the existing error string touched) and `machines/focus.rs` with 21m.

## Evidence

On Linux, test-first changes failed to compile without the new probe helpers. The first wake test also exposed the need for a second reload to drain delivery before claiming the ticket. The final scoped suite passed 17/17. With the app down, the fake recorded exactly `send --json --if working t41 [docket] ready: test-1.1`, preserved the live label, and did not resend after restart. With hc removed, Local remained selected and the accepted answer read back from disk; capacity reported null running, repo_running and remaining. Existing far focus tests verified qualified chat targets. The passive-core test recorded only status while down, then status and ls while up.

I temporarily selected the Dock branch on Linux with isolated fakes: `coordinator_controls` passed including rejected focus without a launcher invocation and successful focus after app recovery. CLI coordinator, graph, discovery, questions, remote, stalled and steps passed (102 tests). Restored the OS selector before the final gate. This is not native Mac evidence. `docket check` in main returned valid, no errors, seven unrelated warnings. `git diff 120a0245de7082326dfe3fdf9df729dda79a80bf...HEAD --check` clean.

## Review notes

- Standards: fixed the initial platform boundary violation by moving host selection and path construction into `docket-platform/src/herdr.rs`. Fixed a test-only Clippy warning. No new machine state, expectation or lint exception. No open finding.
- Spec: fixed the old launch PATH assertion and added the app-down Focus click in `input_tests/wake.rs`. Kept #281/#285/#286 routing, outcomes and pending notices intact. No open implementation finding. Real desktop focus is owner-only, not judged here.
- Risk: child-only PATH, a scratch HOME and system-client guards protect fixture isolation; the core fixture pin still precedes PATH discovery. Existing deadlines bound both status and operation. No journal, wire or retry-policy changes. Executed regression tests for scoped restart, uncertain delivery, saved answers and far focus passed. Status is a preflight, not an atomic guarantee if a core exits between two processes. Native status format and timing remain to verify.

## Mac coordinator — remaining display-free verification

From the integrated checkout, using the approved Mac routine, run serially. No UI command, focus command, real project or real message is needed. The window tests below use GPUI's test harness and recording executables, not `docket ui`. If a test needs a display, stop and leave that check to CI/owner. If a system hc is detected by the CLI fixture guard, do not bypass it.

```sh
export CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3
nice -n 19 cargo test --locked -p docket-platform --features client --lib herdr::tests
nice -n 19 cargo test --locked -p docket-core --lib herdr::mac::tests
nice -n 19 cargo test --locked -p docket-cli --no-default-features --test stalled -- dock_finds_the_user_client_only_on_mac absent_herdr_does_not_reoffer_claims_as_board_work
nice -n 19 cargo test --locked -p docket-cli --no-default-features --test graph
nice -n 19 cargo test --locked -p docket-window --lib -- input_tests::wake::scoped:: input_tests::wake::coordinator_controls machines::focus::paired::
```

Expected at this head: exit 0 each, 1, 1, 2, 5 and 20 tests passed respectively, 0 failed. The Mac-only assertions require `running:1` with ticket `docket-dnc.37.3` from the user link, the expanded child PATH, no start on failed Focus and the existing unavailable message. For an already running core, `hc server status --json` should exit 0 with a positive numeric `pid`; `herdr-app status >/dev/null` should exit 0 only with a responding app. No starting or stopping either service for this check. Actual visual focus not exercised.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0. Linux log `/tmp/docket-lqi11-final.log`. Rust suites passed; missing evidence/recommendation warnings were fixture output, not build warnings.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (1045 tests, 0 expectations)
Ran 10 tests in 0.285s
OK
Ran 23 tests in 0.005s
OK
```
