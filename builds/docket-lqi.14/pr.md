## Summary

First part of two-finger swipe through history on the Mac (macOS slice M): a trace of what the trackpad actually delivers, and tests that pin today's behaviour. It does not yet change how a swipe is handled. The ticket stays open.

```diff
 on the Mac, with DOCKET_TRACE_GESTURES=1
+  the window writes one line per gesture event (scroll, navigate, pinch) to its error output
 without the variable, and on Linux
   nothing changes
 tests (run on Linux and on the hosted Mac)
+  a finished swipe moves exactly one step in history
+  scrolling alone never navigates
+  panning the Graph, including its momentum, never navigates
+  going Back never repeats an action
```

Why only this much: the spec says to trace real events before translating them, and no build may run a Mac. The pinned GPUI version turns a finished swipe into the same event as a mouse's Back button, drops cancelled swipes, and carries no mark of where the event came from. Guessing a translation from scroll distance could break real mouse buttons, so nothing is guessed. Your trace decides which of three ways this finishes: it works as it is; docket's Mac layer must use the system's swipe tracking; or GPUI itself must change.

## Try it

After this is merged, one step on the Mac will ask you to run the window once with the trace on, make a fixed list of swipes, and send back the small file it writes. Nothing to try on Linux.

## Evidence

- **Before:** no trace; swipe behaviour on the Mac unknown and untested.
  **After:** hosted Mac run 49624763813 passed at the final commit (464 window tests, including the four above).
- `scripts/gate.sh` exited 0 on Linux.

**Not verified:** everything about a real trackpad. A hosted Mac run has no trackpad and no screen.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

A Mac-only listener that only observes, and only when the variable is set.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
