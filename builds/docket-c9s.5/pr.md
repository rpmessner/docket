## Summary

Tickets: docket-c9s.5
Design: None: nothing a user sees changes.

docket's background reads no longer start a Herdr server. When none is listening, the window shows its existing **Herdr offline** state instead of starting one; when one is running, everything is as before.

```diff
 every background hc call (snapshots, coordinator, machine listing)
+  resolve the Herdr socket (HC_SOCKET, Herdr's socket config, standard runtime/state paths)
+  nonblocking connect, then close
+  nothing accepts -> don't run hc; footer: Herdr offline
+  pin hc to that socket and give it a state folder it cannot create (XDG_STATE_HOME=/dev/null),
+  so hc cannot start a server even if the one we just saw dies before hc connects
   run hc against that socket
 Linux: had no check at all
-macOS: 'hc server status --json' as the check (in hc 0.1.23 this may itself start a server)
+macOS: the same socket check as Linux
 Add machine: can still wake Herdr, as before
```

Code moved from docket-core into docket-platform, where OS and socket handling belong.

Protected `scripts/` paths changed: `scripts/check-herdr-no-autostart.py` (new: a real-binary Linux check for an absent server and for a server that vanishes between the check and the call), `scripts/mac/check.sh` (keeps the extra Herdr snapshot step, renamed "Herdr snapshot timing and history") and `scripts/mac/test_check.py` (that step's failure case and the updated pass and skip counts).

Rebased by merge onto `main` after pull requests 416 and 497; the conflicts with pull request 490 (tests can no longer reach a live Herdr) keep both sides: passive reads in production, isolated recorders in tests.

## Evidence

- **Before:** opening the installed window in a scratch session started a Herdr server (scratch core PIDs `[]` -> `[968432]`), and reusing `hc server status --json` still started one ([hc v0.1.23 unix.rs](https://github.com/herdrdev/herdr-core/blob/v0.1.23/crates/herdr-core/src/platform/unix.rs): `status_may_start_core()` returns `true`).
- **After, Herdr not running:** `scripts/check-herdr-no-autostart.py` against the real `hc` reports `Herdr unreachable; no scratch core or startup lock`; the window shows Herdr offline, `docket coordinator --json` says `unreachable`, and no core appears.
- **After, Herdr running:** `docket coordinator --json` matches the old build, and the core PID is unchanged.
- Tests with real Unix listeners cover a stale socket, recovery on a new listener, snapshots and machine listing through the same check, and the server vanishing between two reads. `scripts/mac/check.sh` now runs that regression by default.
- **The gap between the check and the call, before:** `scripts/check-herdr-no-autostart.py` with a server that vanishes after the check fails with `hc started a core after successful preflight`. **After:** `Held socket removed after preflight; Herdr unreachable, no core or startup lock`.
- **Held socket (a holder process survives a dead server):** with a scratch `hc 0.1.23` on Linux, after the server was killed the holder lived on and the socket refused connections, so the check reports unreachable. The earlier report of a connect succeeding was macOS with 0.1.21; not rerun on macOS in this round.
- Live reads are unchanged with the guard: `hc ls --json` and `hc machine ls --json` return the same replies with and without it.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at the published head; the conflict round's own gate passed at 69ad925f.
- **Mac (work_mac, scratch home and runtime, made-up data, 5f4d6114):** `check.sh --full` passes the new 'Herdr reads require a listening socket' step; the other 11 failures are the known ones #474 fixes, which this branch doesn't contain. `docket coordinator --json` with no Herdr reported unreachable, and no herdr-core started. The live window, Herdr, enrollment and LaunchAgent were unchanged.
- **Not verified:** macOS at this head (the Mac run above was at the first head, before the guard and the merge); the Mac check is requested at the published head. The guard relies on `hc 0.1.23` creating its state folder before it starts a server; a Herdr version that changes that order needs `scripts/check-herdr-no-autostart.py` rerun.

## Merge Danger

**Door:** two-way

**Blast Radius:** herdr-reads

Every background Herdr read on Linux and macOS goes through the new check; a wrong socket path would show Herdr offline while Herdr runs.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
