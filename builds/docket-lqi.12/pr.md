## Summary

Tickets: docket-lqi.12

On macOS the window uses Command shortcuts: Command-A, C, X and V in text fields, Command-C for selected text, Command-[ and Command-] for back and forward, Command-W to close and Command-Q to quit. Selecting text alone does not touch the Mac clipboard. Quitting releases the window's socket.

```text
key map, chosen at the platform boundary
  Linux   Control shortcuts and the primary selection (unchanged)
  macOS   Command shortcuts; selection never copies by itself
close / quit
  release the socket on shutdown, so the next launch is not refused
  available even while the add-machine form has the keyboard
```

## Try it

On the Mac: copy `café 🦀` in another app, select a title in docket without copying, press `/` in List and Command-V: the search shows `café 🦀`, not the title. Command-[ then Command-] returns to List with the search intact. Command-W closes; Command-Q quits and the next launch starts normally. The full isolated step is in the ticket's report.

## Evidence

- **Before:** Mac users got the Linux key map.
  **After:** 43 focused window tests pass on Linux with both key maps: Unicode copy, cut and paste, explicit copy of selected text, unchanged clipboard on selection, Option-arrows in fields, an unsent answer kept across history, and socket release. `scripts/gate.sh` exited 0 on the branch merged with the current integration branch.

No pictures: nothing changes on Linux, and builds never capture a window on the Mac.

**Not verified:** nothing has run on a Mac at this head. The hosted Mac check runs when this batch reaches `main` or when started by hand; I start one full run after the Mac slices in this batch are merged. Hosted tests cannot show what you see on screen: that check is yours, on the Mac, and its exact step is in the ticket's report (`builds/docket-lqi.12/report-r2.md`, Try it).

## Merge Danger

**Door:** two-way

**Blast Radius:** small

Keyboard handling on macOS, and socket cleanup on quit for both systems.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
