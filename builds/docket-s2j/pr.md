## Summary

In the build limit control, a click on − or + now changes the number once and keeps it. The owner reported the number flashing back and forth after a click. Two causes, both reproduced in tests before the fix:

```text
1. stale read overwrites a saved click
     background read of the limit starts
     click +            -> saved to disk, shown
     the earlier read finishes with the old value   -> shown (the flash)
     next refresh       -> new value again
   fix: a successful save marks the time of the write, so the existing guard discards reads that
        started before it and reads again

2. clicks within one frame all used the value drawn at render time
     limit 0, click + three times before the next redraw   -> saved 1, not 3
   fix: each click adjusts the current limit, not the one captured when the button was drawn
```

A failed save keeps the saved value on screen next to the error. Only the window control changed; the `docket build-limit` command and the owner-only rule are untouched.

## Try it

After the coordinator installs this: open **Builds** at the bottom right. Click **+** once and wait a few seconds: the number stays one higher. Click **+** three times quickly, then **−** once: it ends two higher than before the burst. Close and reopen Builds: the number is still there. Then put it back to what you want.

## Evidence

- **Before:** `build_limit_click_survives_an_in_flight_reload` failed with "pre-click reload reverted the repo limit"; `build_limit_clicks_before_redraw_accumulate` saved 1 after three clicks.
  **After:** both pass; the second checks 3, then 2 after −, on screen and on disk.
- Also covered: a read that is newer than the write still installs; a failed write shows the saved value and the error.
- Gate: `scripts/gate.sh` exits 0 at this head, which is on the current integration tip (run by the build; nothing has merged since).

No capture: the change is in timing, not in what a still image shows.

**Not verified:**
- Not tried in the owner's real window; the tests use temporary repos.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

One control in the window.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
