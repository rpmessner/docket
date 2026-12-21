## Summary

Tickets: docket-xg4.26
Design: docket-xg4.26 docket-q-1a2d7f6de2c9a97d d2a996aa25a8de67822044b7a448c333068a37e99ec480642eff8e002f196af7 Caption strip
Visual change: docket-xg4.26/open-658: a large epic's Graph opens at 65%, centred on its Building and Blocked tickets; row one holds Epic map, the full title and the pager, row two the counts, zoom and Fit (658).
Visual change: docket-xg4.26/open-1198: the same opening view at 1198.
Visual change: docket-xg4.26/fit-658: after Fit, every ticket shows by ID with its status mark, a bottom rule and lighter edges (658).
Visual change: docket-xg4.26/fit-1198: the same fitted view at 1198.

```text
open Graph for an epic
  if it fits at 100%: open fitted, as today
  else: open at 65%, centred on Building + Blocked
        (none? Ready; none? the first column)
        attention box bigger than the pane: show its top-left
below 65%: nodes show ID + status mark only, lighter edges
```

With #440 merged in, cards wide enough for words keep its status words. Below 65% a card shows only its ID, the shared status mark and a bottom rule. The counts use #440's five states, including Stalled, which never pulls the opening view away from Blocked, Building or Ready.

## Evidence

Made-up data (40-ticket fixture), native window in headless Sway.

Captured: 5ee53984cd9ed73f99097125717a324c31678642 9b7524cc0df398b06ac8d1745f043eeb454cfdb1

| Change | Before | After |
| --- | --- | --- |
| docket-xg4.26/open-658 | ![before](https://github.com/rpmessner/docket/blob/92428ae0705a9fa17672e864b6d90bea483a5cf7/docket-xg4.26/open-658/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/92428ae0705a9fa17672e864b6d90bea483a5cf7/docket-xg4.26/open-658/after.png?raw=true) |
| docket-xg4.26/open-1198 | ![before](https://github.com/rpmessner/docket/blob/92428ae0705a9fa17672e864b6d90bea483a5cf7/docket-xg4.26/open-1198/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/92428ae0705a9fa17672e864b6d90bea483a5cf7/docket-xg4.26/open-1198/after.png?raw=true) |
| docket-xg4.26/fit-658 | ![before](https://github.com/rpmessner/docket/blob/92428ae0705a9fa17672e864b6d90bea483a5cf7/docket-xg4.26/fit-658/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/92428ae0705a9fa17672e864b6d90bea483a5cf7/docket-xg4.26/fit-658/after.png?raw=true) |
| docket-xg4.26/fit-1198 | ![before](https://github.com/rpmessner/docket/blob/92428ae0705a9fa17672e864b6d90bea483a5cf7/docket-xg4.26/fit-1198/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/92428ae0705a9fa17672e864b6d90bea483a5cf7/docket-xg4.26/fit-1198/after.png?raw=true) |

- **Before:** the rendered Graph tests failed on the tip: a 40-ticket epic opened fitted at 39% (658) or 47% (1198), titles unreadable.
  **After:** the opening Graph pane matches the picked Caption strip pictures pixel for pixel; 55 focused Graph tests pass. Small graphs still open at 100% with ID and title.
- One older wire test assumed opening at 25%, so one zoom step gave 35%. It now checks the 10-point step itself.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at 9b7524cc on base 5ee53984. The 658 captures match the previous round byte for byte; at 1198 the Graph pane is pixel-identical and only the right pane shows the newer Needs you view.

## Merge Danger

**Door:** two-way

**Blast Radius:** Graph

Opening camera and toolbar layout only; graph layout, pager and node actions are unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
