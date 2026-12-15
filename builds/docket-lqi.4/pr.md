## Summary

On the Mac, `docket ui state`, `ui send` and `ui events` address exactly one running window (macOS slice C).

```diff
 starting a window on the Mac
+  takes a lock on its private runtime folder before looking for peers or opening its socket
+  two windows starting at once cannot both claim the same address
+  a claim left by a killed window is detected and replaced
 the CLI talking to a window
+  refuses when the window's process is not the one it expected
+  reports two live windows as ambiguous instead of picking one
+  every read and write has a size limit and a deadline: a window that connects and says nothing cannot hang the command
 Linux
   unchanged
```

## Try it

After this is merged, one step on the Mac: paste the block from the report. It opens two windows with separate settings; the first Graph command should change window A alone, the second B alone, and each events output should list only its own window.

## Evidence

- **Before:** the first hosted Mac run failed one test: `ui events --summary` returned "Invalid argument". macOS refuses a socket timeout change after the other side has closed, even with data still queued. Fixed by reading what is queued without the timeout in that case.
  **After:** hosted Mac run 49626880091 passed at the final commit: both builds, the claim race, the closed-peer case, the events summary and all five window-address tests.
- Three faults found by tests written first and fixed: the CLI accepted a state from the wrong process; it accepted an oversized events reply; the writer accepted an oversized header.
- `scripts/gate.sh` exited 0 on Linux.

**Not verified:** two real windows on a Mac screen. That is the step above.

## Merge Danger

**Door:** two-way

**Blast Radius:** medium

The control connection between the CLI and the window is used on Linux too: its reads and writes now have limits (10 s read, 5 s write, 256 MiB payload). A very slow reply that used to succeed would now fail with a clear error.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
