## Summary

Tickets: docket-lqi.5

Design: None: nothing a user sees changes.

The Mac coordinator's run of the Dock launch check on work_mac passed the background check but ended `FAIL focus`, which covers two different things. The check now says which.

```diff
 after the --machine refusal
-  if front app or window count changed, or plain `docket ui` printed anything: FAIL focus
+  front app or window count changed  -> FAIL focus-after-machine front=<docket|other|none> visible=<N>  (or gone)
+  plain `docket ui` exited nonzero   -> FAIL reuse-output exit N
+  plain `docket ui` printed stdout   -> FAIL reuse-output <first 80 characters>
```

From the code: the `--machine` refusal neither activates nor changes windows. Plain reuse is silent when it confirms the window came forward, and by design prints "A docket window is already open." when it cannot confirm it within about a second (osascript activation and a frontmost check, per `docs/specs/macos.md`). That fallback is the likely cause; the next run will say.

## Try it

Run on work_mac by the docket coordinator there; nothing for the owner.

## Evidence

- A fake probe and CLI reproduced `FAIL focus` for both causes, and an uncaught error, before the change; all 7 launch tests pass after.
- `scripts/gate.sh` exited 0 on Linux.
- The Mac rerun is in progress with the Mac coordinator.

## Merge Danger

**Door:** two-way

**Blast Radius:** scripts (the Mac check's failure text only)

🤖 Generated with [Claude Code](https://claude.com/claude-code)
