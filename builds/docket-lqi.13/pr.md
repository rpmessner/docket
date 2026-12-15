## Summary

Tickets: docket-lqi.13

On a Mac trackpad the Graph pans with two fingers (with momentum) and zooms with a pinch, anchored under the pointer and limited to 25%–300%. It follows the system scroll direction and does not trigger back/forward swipes. Dragging and a notched mouse wheel work as before.

```text
scroll event at the platform boundary
  Linux   every scroll is a wheel step = zoom; pinch ignored (unchanged)
  macOS   precise scroll (trackpad)  -> pan, in the system's direction, momentum included
          line scroll (mouse wheel)  -> zoom
          magnify (pinch)            -> zoom at the pointer, 25%..300%
```

## Try it

On the Mac, in Graph: slide two fingers diagonally and let go: the graph pans and coasts, with no zoom. Pinch in and out: the point under the pointer stays put and zoom stops at 25% and 300%. Try with Natural scrolling on and off. The full isolated step is in the ticket's report.

## Evidence

- **Before:** a trackpad scroll zoomed the Graph, as a wheel does.
  **After:** tests on Linux feed both kinds of scroll and pinch through the Mac mapping and check pan distance, the zoom anchor and the limits; the Linux mapping tests are unchanged. `scripts/gate.sh` exited 0 on the branch merged with the current integration branch.

No pictures: nothing changes on Linux, and builds never capture a window on the Mac.

**Not verified:** nothing has run on a Mac at this head. The hosted Mac check runs when this batch reaches `main` or when started by hand; I start one full run after the Mac slices in this batch are merged. Hosted tests cannot show what you see on screen: that check is yours, on the Mac, and its exact step is in the ticket's report (`builds/docket-lqi.13/report-r2.md`, Try it).

## Merge Danger

**Door:** two-way

**Blast Radius:** small

Graph input on macOS. The Mac legend text under the Graph changes to describe both gestures.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
