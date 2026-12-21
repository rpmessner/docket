## Summary

Tickets: docket-lqi.14

Design: None: nothing a user sees changes.

The owner's Mac trial of pull request 282 failed: a page swipe did not travel ticket history. Two causes, both fixed:

```diff
 two-finger swipe (AppKit trackSwipe, "Swipe with two or three fingers")
-  completed +1 -> Forward        (at the newest visit Forward does nothing)
+  completed +1 -> Back, -1 -> Forward   (WebKit's sign: left-to-right Back is positive)
 three-finger swipe (NSEvent swipeWithEvent)
-  remote tabs: no handler (returned before the capture monitor)
+  local and remote roots both install one Navigate handler; one travel per swipe
 tab strip, Graph, Finished strip
   two-finger horizontal scroll keeps scrolling; never travels history
```

All four macOS settings are handled: off (nothing), two fingers, three fingers, two or three. `docket ui --swipe-log` prints the last 32 swipe and scroll events (phase, momentum, deltas, enabled flag; no names, paths or text) so a Mac coordinator can see what macOS delivered without a trace session.

## Try it

On the Mac, open a ticket in Docket, then another. Swipe right with two or three fingers: it goes back one visit; swipe left: forward again. Scroll the tab strip sideways with two fingers: the tabs move and the page stays.

## Evidence

- Before: at baa7f164 the tracker sent +1 to Forward (`gestures.rs`), and a headless remote-tab Back stayed put. After: tests pin +1 Back, -1 Forward, one travel per completed swipe, nothing on reversal or cancel, three-finger Navigate on local and remote, and scrolling over overflowing tabs never travelling.
- Swipe log: bounded queue, one writer, 32 rows; reads without launching or focusing a window; refuses `--machine`.
- `scripts/gate.sh` exited 0 on Linux (622 window tests). GitHub's full macOS run on this branch before the base merge passed: https://github.com/rpmessner/docket/actions/runs/49977436521. The base currently fails the Mac build on an unrelated warning, fixed in pull request 296, so a rerun waits for that.
- Not verified here: a real trackpad. That is the owner's try on work_mac after install.

## Merge Danger

**Door:** two-way

**Blast Radius:** macOS gestures

If macOS delivers something unexpected, `docket ui --swipe-log` shows it; no history or data changes beyond the travel itself.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
