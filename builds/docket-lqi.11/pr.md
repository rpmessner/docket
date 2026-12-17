## Summary

Tickets: docket-lqi.11

Design: None: nothing a user sees changes.

On macOS, Docket opened from the Dock has a short PATH, so it couldn't find `hc` and treated Herdr as down: no build counts, no ready or answer wakes. Now it finds the Herdr tools in the usual Mac places and checks Herdr's core server, not the desktop app, before routing.

```diff
 find hc / herdr-app / coordinator-start
-  inherited PATH only
+  inherited PATH + ~/.local/bin, /opt/homebrew/bin, /usr/local/bin (macOS); docket's own dir still first
 before reading or waking builds
-  any hc answer
+  hc server status --json reports a live pid within the caller's deadline
 Focus (local and far)
+  checks herdr-app status separately; a closed desktop app no longer stops wakes
```

## Evidence

- Test-first on Linux with the Mac path forced: with the app down, a wake reached the fake exactly once (`send --json --if working t41 [docket] ready: test-1.1`), kept the live label and did not resend after restart; with `hc` missing, Docket reports Herdr unavailable instead of guessing.
- work_mac, under the Mac routine: docket-lqi.11-mac-1 passed four of five; the fifth, `step_after_move`, passed three of three alone (mac-2). It failed only under load because a test fake shared a 250 ms deadline across five calls. Test fakes now get their own budget; the production deadline is unchanged. docket-lqi.11-mac-3 at ae00f048: 21 passed, 0 failed in the full parallel run.
- GitHub's macOS run (full) at 0d3964d2 passed after the command-line test fakes learned to answer the Mac core check (run 49981741005). The first run, 49978161466, failed on those fakes only.
- `scripts/gate.sh` exited 0 on Linux.

## Merge Danger

**Door:** two-way

**Blast Radius:** macOS routing

Linux lookups are unchanged. On a Mac where Herdr lives elsewhere, Docket still reports Herdr unavailable, as before.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
