# docket-c9s.5 — Conflict round for PR #482

**Passing HEAD:** `69ad925fb6baaf2a87521218aae9a7e63121bbd4` on `fix/docket-c9s.5-no-autostart`. Clean worktree; nothing pushed. The cached integration ref already pointed to the requested `87e8c8a9b6f5daa20a41e661927cf232ca594e51`, so I merged that commit as the second parent without fetching.

## Changes and conflict resolutions

| Conflict | Resolution |
|---|---|
| `Cargo.lock` | Regenerated with `nice -n 19 /usr/sbin/mise exec -- cargo generate-lockfile --offline`; the only difference from the integration tip is adding `toml` to `docket-platform`'s locked dependencies. |
| `crates/docket-cli/tests/commands.py` | Kept #490's fixture-root isolation and separate Darwin runtime path. The standalone harness supplies its own short listener path and scratch environment for production-binary runs; dropped the fake `server status` handshake. |
| `crates/docket-cli/tests/support/mod.rs` | Kept #490's fixture-root sandbox. Rust CLI tests use the recording-only path and do not need synthetic listeners. |
| `crates/docket-core/src/herdr.rs` | Kept #490's test-only client selection, recording-script validation and notice-fixture requirement. Real operations use the shared platform preflight; recorded operations use the isolated recording command. Explicit `machine add` remains startable. |
| `crates/docket-platform/Cargo.toml` | Kept the integration tip's Linux dependencies and enabled the Unix socket and endpoint-config dependencies on both Linux and macOS. |
| `crates/docket-platform/src/herdr.rs` | Kept both the nonblocking socket probe and #490's recording command, which strips inherited Herdr socket/session variables. |

### Protected `scripts/` paths changed

- `scripts/check-herdr-no-autostart.py`: real-binary Linux smoke test for an absent core and a deterministic disconnect between preflight and `hc` connecting. It checks both the process list and the startup lock.
- `scripts/mac/check.sh`: retains the extra default `herdr_snapshot` check. Renamed the step to **Herdr snapshot timing and history**; actual socket acceptance/refusal is tested by the preceding platform suite.
- `scripts/mac/test_check.py`: exercises that step's failure and updates the PASS/SKIP expectations for the combined check script.

## Race and held-socket evidence

`hc 0.1.23` has no passive flag; on Unix even `server status` can enter `connect_or_start`. Docket pins the probed endpoint with `HC_SOCKET` and gives passive `hc` processes `XDG_STATE_HOME=/dev/null`. Live RPCs don't use client-side state; `hc` must create its state directory before it can spawn a core. The guard makes that creation fail before startup even if the socket disappears after a successful preflight. It doesn't change the parent's environment or explicit machine registration. No request was sent upstream.

**Real scratch core + surviving holder:** ran `timeout 60 python3 -u /tmp/docket-c9s5-herdr-probe.py` from the build worktree. The probe ran `~/.local/bin/herdr-core ls --json` with scratch `HOME`/XDG paths to reproduce autostart, sent `terminal.run` with `argv=["/usr/bin/sleep", "120"]` over the scratch Unix socket to create a holder, verified the core PID's `XDG_RUNTIME_DIR`, and issued `os.kill(core, signal.SIGKILL)`. It tried both `socket.connect` and a `server.status` RPC while the holder remained alive. Relevant output:

```text
runtime: /tmp/c9s5-310olws_/run initial probe: [Errno 2] No such file or directory pids: {}
docket offline: {'source': 'unreachable', 'reason': 'Herdr is unavailable'} pids: {}
unguarded ls: 0 {"hidden_finished":0,"terminals":[]} core: 1575669
started holder: 1575780
live ('ls', '--json') same reply: True 0
live ('machine', 'ls', '--json') same reply: True 0 {"machines":[]}
docket live: {'source': 'unreachable', 'reason': 'No coordinator is running'}
preflight before core loss: connected
post-SIGKILL with holder: [Errno 111] Connection refused
post-SIGKILL status RPC: [Errno 111] Connection refused
post-preflight guarded ls: 5 ... cannot start core: Not a directory (os error 20)
docket after SIGKILL: {'source': 'unreachable', 'reason': 'Herdr is unavailable'}
cleanup pids: {}
```

The reported held-core socket did **not** reproduce on Linux with 0.1.23: holder PID `1575780` and its child `1575821` survived the core kill, but the preflight refused the dead endpoint. The probe then confirmed the separately launched, state-guarded command could not start a core even after a previously successful preflight. The upstream report tested macOS 0.1.21; native macOS was not run in this round.

**Deterministic regression, real Docket and real Herdr CLI:**

```sh
timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 /usr/sbin/mise exec -- cargo build -p docket-cli --no-default-features --locked
timeout 60 python3 -u scripts/check-herdr-no-autostart.py target/debug/docket "$HOME/.local/bin/herdr-core"
```

The harness holds a connectable socket, then a client shim removes its name before handing off to the real client. Before the state guard, the absent-core case passed but the race failed with `AssertionError: hc started a core after successful preflight`; the harness stopped scratch PID `1245470`. After the guard, exit 0:

```text
Herdr unreachable; no scratch core or startup lock
Held socket removed after preflight; Herdr unreachable, no core or startup lock
```

The focused `cargo test --locked -p docket-core --test herdr_snapshot` passed (1 test). `cargo test --locked -p docket-platform --features client herdr::` passed (2 tests, including the missing and stale listener regression). `python3 -B -m unittest discover -s scripts/mac -p test_check.py` passed (6 tests). `docket check --json` in the main checkout returned `valid: true` with existing warnings.

## Review notes

- **Standards — Ready.** Reviewed the diffs against the brief's original base and the merged integration tip. Kept the Unix logic in `docket-platform`; no lint relaxations. The first gate caught Clippy's requirement for a literal `#[cfg(test)]` module (`53c2ae38`); the next gate caught stale Mac harness counts (`69ad925f`). Both were fixed and the gates rerun.
- **Spec — Ready.** The same production client guards snapshot, machine-list and other ordinary calls. No core is launched for an absent listener or a disconnect after preflight. Live Linux reads matched; no new UI behavior beyond the existing offline state. #490's test builds still allow only isolated recorders. The native Mac check and visual verification at this exact HEAD were not run; no new window or preview was opened this round.
- **Risk — Ready for the tested Herdr version.** Real Linux CLI and Docket runs prove a live connection needs no client state and `hc 0.1.23` cannot spawn after the state-directory check fails. A future Herdr version that changes its startup order or makes these RPCs need client state would require rerunning the smoke test. No on-disk format or wire changes.

The broad restore command was refused (`BLOCKED: broad git checkout/restore can discard local changes.`): `git restore --source=87e8c8a9 --worktree -- Cargo.lock crates/docket-cli/tests/commands.py crates/docket-cli/tests/support/mod.rs crates/docket-cli/tests/coordinator.rs crates/docket-cli/tests/executable/mod.rs`. I used targeted conflict edits and Cargo regeneration instead. The coordinator was notified.

## Final gate

From `~/dev/utils/docket` in `t5k4`:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-c9s.5 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Exit 0: `check_gate docket-c9s.5: ok`; `gates fix/docket-c9s.5-no-autostart: ok`. `gates.json` records the exact one-command list and passing HEAD `69ad925fb6baaf2a87521218aae9a7e63121bbd4`. Its tracked base is `4b438090dfa7922a3cd327c71baa33ab37d7cbaa`; the tested HEAD also contains the requested `87e8c8a9` integration tip.

Commits: `9a84e6a8` (conflict resolution and race guard), `53c2ae38` (test module lint), `69ad925f` (Mac check-script counts and label). Scratch runtimes were removed; recorded scratch PIDs are gone. No child agents. Finished command terminals for coordinator retirement: `t5gx`, `t5h4`, `t5h9`, `t5hh`, `t5k4`.
