## Summary

Tickets: docket-lqi.5

Design: None: nothing a user sees changes.

The Dock launch check on work_mac ended `FAIL not-background front=docket visible=1`: Docket was the front app the moment the owner pressed Return after clicking the terminal. One reading cannot say whether Docket took focus back or macOS reported it late. The check now records what happens next.

```diff
 after Return
   first reading decides, as before (no retry to pass)
+  sample front app and Docket's visible windows every ~100 ms for 3 s
+  on FAIL print "After Return:" with the first reading and each change, with elapsed time
```

The code read found no activation from `ui send`, `ui state`, refresh or reconnect. The one candidate is the single `cx.activate(true)` after the window opens, if it takes effect late. No product change until the trace shows it.

## Try it

Run on work_mac by the docket coordinator there, with the owner's OK; it sends the `After Return:` lines and RESULT.

## Evidence

- Four new tests: duplicate readings collapse, visibility changes and distinct background processes show, and the trace prints only on failure. A mocked `main()` keeps `FAIL not-background front=docket visible=1` and adds the trace.
- `scripts/gate.sh` exited 0 on Linux.
- The real Mac run has not happened yet.

## Merge Danger

**Door:** two-way

**Blast Radius:** scripts (the Mac check only; adds 3 s before the machine step)

🤖 Generated with [Claude Code](https://claude.com/claude-code)
