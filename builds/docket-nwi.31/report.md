# docket-nwi.31: isolate test notices from live Herdr

## Cause

Six `slots::window::tests` in the docket-nwi.30 working tree share an `app-1` fixture. They injected a snapshot for ranking, but `Machine::read_with` still called `Machine::notify` after it saved a grant. `notify` fetched a separate, live coordinator snapshot. The global route covered the scratch repo, so `Wake::Granted` sent to the global coordinator and appended “This repo has no coordinator.” One test granted the slot a second time.

I reproduced seven matching sends to a recording `hc` standing in for the global coordinator. I did not contact live Herdr or independently attribute each historical batch. The capacity-snapshot tests I inspected on docket-p9m.19.6 use a scratch `hc` and the `docket` prefix, not this `app-1` fixture.

## Changes

- `crates/docket-cli/src/slots.rs` now requires a notifier at the slot reader boundary. Production callers still notify after a successful history append and outside the lock, with the same route and wording. A transaction fixture can supply a recorder or a no-op.
- Rust test builds, including the separate CLI executable used by Rust and Python contract tests, cannot resolve the live `hc`. They must pin a recorder or declare a scratch fixture root. Fixture commands strip inherited Herdr socket and session overrides. A notice without a recorder panics before recipient lookup, so best-effort delivery cannot silently swallow the test failure.

## Evidence

- Original replay (`t540`): `cargo test -p docket-cli --locked --bin docket slots::window::tests -- --nocapture` passed all six tests and recorded seven `app-1` sends. I used a scratch copy of the nwi.30 working source with a loader-signature adjustment needed to compile it. The same replay with only the injected notifier changed (`t548`) passed all six tests with zero new ambient `hc` calls.
- Guard regression (`t541`, then `t545`): `cargo test -p docket-core --locked --test herdr_isolation` initially recorded one send and failed because the test did not panic. With the fix, the test passed without calling ambient `hc`.
- Merged-head focused checks (`t560`): 55 CLI slot tests, 2 CLI read tests including the Python contracts, and 2 Herdr isolation tests passed. The ambient recorder logged zero new calls. It still had 53 lines: 52 from the red probes and one non-notice `exec` from the optional live contract probe. The retained log is `/tmp/docket-nwi31.dlIAZ2/hc.log`.

## Review notes

- Standards: Clippy caught dropped canonicalization errors in the first draft. The platform boundary check also caught runtime and OS handling in core. Both are fixed. The platform tests, Clippy, and formatting passed.
- Spec: The nwi.30 replay verifies the original route is gone with an injected notifier. The unconfigured-send regression verifies failure before contacting `hc`. The existing CLI grant test still records precisely one notice across reads. No open findings.
- Risk: Workspace verification caught two fixture regressions: the Python CLI suite needed to declare its recorder root, and a removed pinned recorder had to retain `NotFound`. Both are fixed and verified. Cargo's normal-only CLI dependency graph excludes `herdr-test`. Native macOS and the optional live `hc exec` contract were not exercised. The gate used that contract's existing skip when `hc` is absent from PATH.

## Recorded gate

Implementation commit: `a3079ed1fcf74800d451d2aa87651f2c9a74209b`. Passing head: `7bfe5b4e6844722935cec699c970a1805a2a0695`, merged with `5ee53984cd9ed73f99097125717a324c31678642`. Per coordinator direction, I did not merge `333b2cb8`; it changed none of this ticket's paths.

```sh
cd ~/dev/utils/docket
timeout 6000 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.31 --gate-timeout 5400 --gate 'nice -n 19 env -u HC_SOCKET -u HC_TERMINAL_SOCKET -u HC_TERMINAL_ID -u HC_SESSION XDG_RUNTIME_DIR=/tmp/docket-nwi31.dlIAZ2/run PATH=$HOME/.cargo/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/bin CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

`t563` exited 0 and printed `check_gate docket-nwi.31: ok` and `gates fix/docket-nwi.31-test-notices: ok`. `gates.json` records the exact command and passing head. `docket check` reported no errors. The worktree is clean. No preview or child agent sessions were needed. No implementation work remains; publication belongs to the coordinator.
