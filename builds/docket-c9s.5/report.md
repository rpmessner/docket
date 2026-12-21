# docket-c9s.5 — Keep Herdr reads passive

Commit `5f4d61143a60caba74f683913e4433154c0e9e75` on `fix/docket-c9s.5-no-autostart`. The worktree is clean. The integration tip was still the brief's base, `40833877aa09603d4933ec455ff2bb578aa23583`.

## What changed

On Linux and macOS, `docket-platform` resolves the Herdr socket using `HC_SOCKET`, Herdr's `socket` config, or its standard runtime/state paths. Before each background `hc` call, it opens a nonblocking connection to that socket and closes it. If nothing accepts, docket does not invoke `hc`; the existing footer says **Herdr offline**. If a core accepts, docket sends the same `hc` command to the checked endpoint. Explicit **Add machine** can still wake Herdr. No footer text, file format, or Herdr API changed.

The old Linux client skipped the check. Reusing the old macOS command, **`hc server status --json`**, also started a scratch core with **`hc 0.1.23`**. This matches the tagged [Unix implementation](https://github.com/herdrdev/herdr-core/blob/v0.1.23/crates/herdr-core/src/platform/unix.rs), where `status_may_start_core()` returns `true`. The new Mac path avoids that command too.

## Evidence

- **Baseline, real window:** opening the installed base binary in headless Sway changed the scratch core PID list from `[]` to `[968432]` and showed **No coordinator**. Reusing the status command still autostarted a core. The real-binary CLI smoke test also failed against that intermediate build with `docket started a scratch herdr-core`.
- **Final Linux build, offline:** `python3 scripts/check-herdr-no-autostart.py target/debug/docket "$(command -v hc)"` returned `Herdr unreachable; no scratch core or startup lock`. In headless Sway, the window showed **Herdr offline**, `docket coordinator --json` reported `unreachable`, and the scratch core list stayed `[]`. Screenshot: `evidence/offline.png`.
- **Final Linux build, online:** with one scratch core already listening, candidate and baseline `docket coordinator --json` matched. The window showed **No coordinator**, and the core PID remained the same. Screenshot: `evidence/online.png`.
- **Regression tests:** the production-client fixtures cover a stale socket, recovery on a new listener, terminal snapshots and machine listing through the same probe, and socket loss between `ls` and `get`. Explicit machine registration still runs without a listener. The default `scripts/mac/check.sh` now runs the socket regression; the Mac check-script tests passed locally (6 tests). A real Mac run is pending coordinator publication and `work_mac` verification.
- **Cleanup:** stopped only cores owned by the scratch runtimes, checked their PIDs against `XDG_RUNTIME_DIR`, closed each scratch window and compositor, and confirmed no processes remained in either smoke-test runtime. No child agents were started. Command terminals for retirement: `t4y6`, `t4y7`, `t4y9`, `t4yv`, `t4yx`, `t4z5`, `t4z7`, `t4zd`, `t4zm`, `t4zw`, `t4zy`, `t501`, `t505`, `t50c`, `t50g`, `t50j`, `t50n`, `t50r`.

## Review notes

- **Standards — Ready.** Moved socket and OS handling out of core into `docket-platform` after the boundary guard caught it. Updated recording fixtures to use real Unix listeners; kept test-only setup out of production policy. No open findings.
- **Spec — Ready for the approved socket preflight.** Real Linux checks verify both stopped and already-running cores. The shared guard also covers machine listing; explicit registration and desktop launchers are separate. Native macOS behavior is still to be checked at this head.
- **Risk — One upstream limitation.** The real window and CLI prove a missing listener does not trigger a spawn. The guard is repeated for every command, not just once per refresh. If the core dies after a successful probe and before `hc` connects, `hc` can still autostart in that interval. Closing it requires a native no-autostart option; the coordinator has this as an upstream follow-up. No new persistence or wire format.

## Final gate

From `~/dev/utils/docket`, in `t50r`:

```sh
timeout 6000 python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-c9s.5 --gate-timeout 5400 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Exit 0: `check_gate docket-c9s.5: ok`; `gates fix/docket-c9s.5-no-autostart: ok`. `gates.json` records the exact gate list (one command) and passing HEAD `5f4d61143a60caba74f683913e4433154c0e9e75`. `docket check` returned `valid: true` with existing checkout warnings.
