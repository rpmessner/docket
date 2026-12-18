## Summary

Tickets: docket-xg4.5
Design: docket-xg4.5 docket-q-40634b08588e6fcb 63f46136a1df695f0ca98b49ea51dc45fa93b1055e0dee98d64ff971de77b477 Edge cue
Visual change: docket-xg4.5/1198-dark: a scrollable List shows a soft fade and a short centred handle at the edge with more content; 1198 dark.
Visual change: docket-xg4.5/1198-light: the same at 1198 light.
Visual change: docket-xg4.5/658-dark: the same at 658 dark.
Visual change: docket-xg4.5/658-light: the ticket reader at 658 light, fading above its footer with the handle mark.

```text
scroll pane (List, Board, reader, decisions, …)
  fits                 → nothing extra
  more below           → bottom fade + subtle shadow + centred handle mark
  more above           → top fade
  scrolled mid-way     → both fades
overlay paints only: it never takes clicks or scroll
```

## Evidence

Captured: c3af265c3f3115478a220ae0919232c088c568b7 19b2ac484a8258ee89ebeae8c967dcfd6eba7586

Made-up data (acme, beacon), 658 and 1198, dark and light.

- Unit tests for the edge rule (fitting, top, mid-scroll, bottom, overscroll) and the handle's placement (centring, narrow clamp, tiny panes skip it).
- Real-render window tests with rendered pixels, wheel scroll and click-through across every wrapped pane.
- Full gate recorded with closeout at the head.

## Merge Danger

**Door:** two-way

**Blast Radius:** scroll panes

Paint only, using existing theme colours; no input handling changes.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
