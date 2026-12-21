# docket-39o build report

Commit: `c71d57e6eba736c4a74fb805fc8b7faa32361b1d` on `fix/docket-39o-large-replies`. The cached integration tip `40833877aa09603d4933ec455ff2bb578aa23583` is its parent. The worktree is clean.

## What changed

The old writer rejected state over 16,384 bytes before sending any header, so the CLI saw EOF. `State` and `Send` now request a v2 reply: a short header with the byte length, then the same state JSON in the body. All CLI state readers use the same decoder, including `install-receipt publish`. The request-header limit, read/write deadlines, PID checks, receipt format, and PNG/JSONL replies are unchanged.

An older CLI gets inline state from a newer window when it fits, or a version error asking it to upgrade. An updated CLI gets a version error asking it to relaunch an older window for `State` or `Send`. The older window rejects those requests before dispatch; the CLI does not retry actions.

## Evidence

Private headless Sway, with a scratch Git repo containing 1,500 deferred tickets and a scratch install receipt at generation 58:

- **Baseline:** the installed binary at `40833877` failed `ui state` and `install-receipt publish SHA` with `missing or too long window message` (exit 2).
- **Patched:** `ui state` returned 23,729 bytes with all 1,500 IDs and the expected `source_sha` and PID. `ui send graph` returned 23,724 bytes; `ui events` succeeded. `install-receipt publish SHA` advanced to generation 59, and `install-receipt --json` returned the same receipt.
- **Mixed versions:** both commands failed with `window control protocol version mismatch` in both directions. Older CLI → newer window said to update the CLI. Newer CLI → older window said to relaunch the window. Neither failure advanced the receipt.
- **Regression test:** `cargo test -p docket-cli --no-default-features --locked --test window_address returns_the_entire_large_window_state` went red before the fix: the CLI saw the reported EOF error and the writer returned `oversized window message`. Afterward, the stamped focused run passed all 8 tests across `window_address` and `install_receipt`; the wire tests passed all 6. `docket check` reported `valid: true` with existing checkout warnings.

### Earlier docket-663 socket flake

The error in `builds/docket-663/gate-fail-1.log` did not identify an oversized Graph request. The old reader used the same error for an empty socket, short EOF before `\n`, or an exhausted header budget. A fragmented request with a newline remains valid because `read_until` keeps reading across chunks. Discovery can legitimately open and close an empty connection when selection is ambiguous, but the test drains those probes before reading the two Graph commands. I did not find how an empty or incomplete connection reached that later accept in the recorded run. The reader now distinguishes empty, unterminated, and oversized headers. Tests pin those boundaries and reject a short body even when its JSON prefix is valid. The exact socket-selection test passed 100 consecutive runs and the full gate.

## Review notes

- **Standards — Ready.** Fixed a missing `Debug` derive and changed the exact-header-limit test to write concurrently so it cannot depend on a platform's socket buffer fitting the frame. No open findings.
- **Spec — Ready.** The real-window checks cover both commands, a reply above 16 KiB, and both mixed-version directions. No UI or state-schema changes. No open findings.
- **Risk — Ready.** The decoder continues from the same buffered connection, consumes exactly the stated byte count, and does not reserve memory based on the declared length. Framing changes only state replies that opt in; older binary payloads retain their limits. Mixed versions need the update and relaunch; the owner window and the macOS desktop were not tested or changed.

## Scratch cleanup and follow-up

The live window's normal startup Herdr reads also run in headless Sway. `crates/docket-window/src/model.rs` calls `window_snapshot()`, which runs `hc ls --all --label … --json` and `hc ls --json` in `crates/docket-core/src/herdr.rs`. Machine discovery also runs `hc machine ls --json` via `crates/docket-window/src/machines/transport.rs`. On Linux, `checked_client` resolves `hc` without the passive preflight used on macOS. The ordinary `hc` calls inherit the window's `XDG_RUNTIME_DIR` and can autostart a core when none is listening. I did not trace which call won startup. A scratch window testing only the control socket should not start a core; use a fake or disabled Herdr client for that smoke test, or make discovery passive when no core is running.

Closed the Sway and docket processes, stopped only the three scratch cores after the coordinator's instruction (PIDs `1760126`, `2584374`, `2600360`), verified no process still used the scratch runtime, and removed the scratch directory. Herdr command terminals for coordinator retirement: `t4wp`, `t4ws`, `t4wt`, `t4wx`, `t4wy`, `t4wz`. No child agent sessions.

## Gate

From `~/dev/utils/docket`, in Herdr terminal `t4wz`:

```sh
timeout 6000 python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-39o --gate-timeout 5400 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Exit 0. `check_gate docket-39o: ok`; `gates fix/docket-39o-large-replies: ok`. `builds/docket-39o/gates.json` records the exact gate command and passing HEAD `c71d57e6eba736c4a74fb805fc8b7faa32361b1d`.

No remaining build work. The coordinator owns publication, installation, relaunch, and verification of the real receipt.
