## Summary

Tickets: docket-lqi.14

Design: None: nothing a user sees changes.

Part 2 of swiping through history on the Mac, diagnosis only. Your first trace showed every two-finger swipe arriving as an ordinary scroll. It could not say which direction, which phase (began, moved, ended, cancelled), whether momentum followed, or which view received it, and the spec forbids guessing a distance threshold. This adds a second trace that records those facts. It does not change how the window handles swipes.

```text
scripts/mac/run.py detail       (your check on the Mac)
  you swipe: back, forward, back then reverse, over the Graph, with the system setting off
  for each: macOS's own scroll phases + the window's, peak and net distance,
            which views saw it, history change
  → five short rows + RESULT
```

`scroll/+2` in your first trace meant the history position moved by two during that prompt, not two scrolls.

## Try it

After this is merged, on the Mac, in the docket checkout: `git pull`, then `python3 -B scripts/mac/run.py detail`. It opens a demo window with made-up data and asks you to swipe. One prompt asks you to turn off "Swipe between pages" in System Settings: turn it back on afterwards. Report the last six lines even if it says FAIL. PASS here means the trace is usable, not that swiping works.

## Evidence

- A replayed gesture through the prompt loop prints five rows plus RESULT, for example `back 11 BCE/SMEM+BCE x41:41 y-2 b2/2 h+0`.
- Review found that a missing macOS event threw away the window's own measurements; a test failed before the fix and passes after.
- `scripts/gate.sh` exited 0: 589 window tests and 9 Mac script tests passed.
- GitHub's full macOS run on this branch: https://github.com/rpmessner/docket/actions/runs/49949384143. I will not merge until it passes.

**Not verified:** on a real trackpad (that is your step). This machine cannot compile the window for the Mac; the new macOS code was checked here alone against the Mac libraries.

## Merge Danger

**Door:** two-way

**Blast Radius:** diagnostics

The Mac window build now names two libraries it already used through another one. The trace writes extra lines only while it runs.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
