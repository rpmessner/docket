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
- GitHub's macOS run (full) passed at e91398bd (run 49989810828), after three Mac-only test fixes: the command-line test fakes answer the Mac core check; the unbundled notification fallback is crate-private, so the Mac build has no unreachable public item (a warning from the base's Notification Center change that fails the Mac build); and the coordinator line's scoped launcher test fakes the Herdr desktop check. Earlier runs 49978161466, 49985146795 and 49986627857 failed on exactly those.
- `scripts/gate.sh` exited 0 on Linux.

## Merge Danger

**Door:** two-way

**Blast Radius:** macOS routing

Linux lookups are unchanged. On a Mac where Herdr lives elsewhere, Docket still reports Herdr unavailable, as before.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
