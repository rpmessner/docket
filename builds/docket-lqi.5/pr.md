## Summary

Tickets: docket-lqi.5

Design: None: nothing a user sees changes.

The Mac Dock launch check failed on work_mac with a bare `RESULT: FAIL not-background`, which covers several different states. It now names what the probe saw, and tells the owner before installing how to place the windows.

```diff
 after Return
-  if Docket is frontmost or its on-screen window count is not 1
-    FAIL not-background
+  if not (another app frontmost and exactly one Docket window on screen)
+    FAIL not-background front=<docket|other|none> visible=<N>
+  if the Docket process is gone
+    FAIL not-background gone
```

| Code | Meaning |
| --- | --- |
| `front=docket visible=1` | Docket still had focus: click the terminal before Return |
| `front=other visible=0` | no Docket window on screen: another desktop, a full-screen terminal or a minimized window |
| `front=other visible=3` | more than one Docket window |
| `front=none visible=1` | macOS reported no frontmost app (this used to pass the step) |

Only `front=other visible=1` goes on. What PASS requires is unchanged.

## Try it

Owner only, on work_mac. I file it as a step after the merge: quit Docket, keep the terminal and Docket on the same desktop with neither full screen, run `scripts/mac/check-launch.sh`, and send the `RESULT:` line.

## Evidence

- Before: fake probe samples `81 1`, `82 0` and `82 3` all gave bare `not-background`; `-1 1` (no frontmost app) passed the step.
- After: a Linux replay through `main()` with the OS calls mocked returns the five codes above; only `82 1` goes on. The new unit tests pass.
- `scripts/gate.sh` exited 0 on Linux.
- The real Mac run is the owner's step and has not been done yet.

## Merge Danger

**Door:** two-way

**Blast Radius:** scripts (the Mac check only)

🤖 Generated with [Claude Code](https://claude.com/claude-code)
