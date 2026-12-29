## Summary

The footer's epic coordinator button never shrinks the epic title to an ellipsis. Where the title doesn't fit the row, it reads "Focus epic coordinator" or "Start epic coordinator", with the full title in the tooltip; where even that doesn't fit, the footer stacks and shows the full title.

```diff
 footer, epic coordinator button, about 600-660 px
-  [Focus Search…   coordinator]          (ellipsis, doubled spaces)
+  [Focus epic coordinator]               tooltip: Focus <full title> coordinator · <summary>
+  or, where that doesn't fit: stacked footer with the full title on its own row
```

Tickets: docket-xg4.51
Design: docket-xg4.51 docket-q-6fe3e0429ef6df26 4fc615b5b4e52dc98cca096fb7916fc7bca56a3bf65ba088b9d535f39b917685 Say epic when the name does not fit (mockup)
Visual change: docket-xg4.51/focus-600-dark: unchanged, stacked with the full title, 600 px
Visual change: docket-xg4.51/focus-620-dark: stacked with the full title instead of "Focus S… coordinator", 620 px
Visual change: docket-xg4.51/focus-658-light: "Focus epic coordinator" instead of the ellipsis, 658 px light
Visual change: docket-xg4.51/start-620-dark: "Start epic coordinator" instead of the ellipsis, 620 px
Visual change: docket-xg4.51/start-658-light: "Start epic coordinator" instead of the ellipsis, 658 px light

- `connection/initiative.rs`: the short-title density renders a fixed word button; the old shrink-with-ellipsis button (`secondary_with_fitted_title`) is removed. The accessible name stays the whole title.

## Evidence

- `epic_button_says_epic_when_the_title_does_not_fit`: Focus and Start with a long title at 600, 620, 640, 658, 660 and 1198 px; every case is the word, the stacked footer or the full-title button, never an ellipsis.
- `the_tooltip_holds_the_full_title_where_the_button_says_epic`.
- Existing footer tests pass unchanged, including the accessible-name test.

Pictures: real `docket ui` in a private headless Sway with made-up data; before is a separate build of main, after is this head; footer crops.

Captured: 817b4155200cfae0b94d04d05acab84165a58a85 147722a87f76610f9d8f49cf2315ed530c0b6384

Final gate: `scripts/gate.sh` through `closeout.py gate`, passing.

## Merge Danger

**Door:** two-way

**Blast Radius:** window

- Tests or automation looking for the shrunk-title button now find the word button; lookups by accessible name still work.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
