## Summary

Tickets: docket-c9s.5
Design: None: nothing a user sees changes.

docket's background reads no longer start a Herdr server. When none is listening, the window shows its existing **Herdr offline** state instead of starting one; when one is running, everything is as before.

```diff
 every background hc call (snapshots, coordinator, machine listing)
+  resolve the Herdr socket (HC_SOCKET, Herdr's socket config, standard runtime/state paths)
+  nonblocking connect, then close
+  nothing accepts -> don't run hc; footer: Herdr offline
   run hc against that socket
 Linux: had no check at all
-macOS: 'hc server status --json' as the check (in hc 0.1.23 this may itself start a server)
+macOS: the same socket check as Linux
 Add machine: can still wake Herdr, as before
```

Code moved from docket-core into docket-platform, where OS and socket handling belong.

## Evidence

- **Before:** opening the installed window in a scratch session started a Herdr server (scratch core PIDs `[]` -> `[968432]`), and reusing `hc server status --json` still started one ([hc v0.1.23 unix.rs](https://github.com/herdrdev/herdr-core/blob/v0.1.23/crates/herdr-core/src/platform/unix.rs): `status_may_start_core()` returns `true`).
- **After, Herdr not running:** `scripts/check-herdr-no-autostart.py` against the real `hc` reports `Herdr unreachable; no scratch core or startup lock`; the window shows Herdr offline, `docket coordinator --json` says `unreachable`, and no core appears.
- **After, Herdr running:** `docket coordinator --json` matches the old build, and the core PID is unchanged.
- Tests with real Unix listeners cover a stale socket, recovery on a new listener, snapshots and machine listing through the same check, and the server vanishing between two reads. `scripts/mac/check.sh` now runs that regression by default.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at 5f4d6114 on base 40833877.
- **Mac (work_mac, scratch home and runtime, made-up data, 5f4d6114):** `check.sh --full` passes the new 'Herdr reads require a listening socket' step; the other 11 failures are the known ones #474 fixes, which this branch doesn't contain. `docket coordinator --json` with no Herdr reported unreachable, and no herdr-core started. The live window, Herdr, enrollment and LaunchAgent were unchanged.
- **Not verified:** a tiny gap remains: if the server dies after the check and before `hc` connects, `hc` can start one; closing it needs an `hc` no-autostart option (owner question docket-q-391a29347351bc16).

## Merge Danger

**Door:** two-way

**Blast Radius:** herdr-reads

Every background Herdr read on Linux and macOS goes through the new check; a wrong socket path would show Herdr offline while Herdr runs.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
