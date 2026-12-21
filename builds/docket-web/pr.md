## Summary

Tickets: docket-web
Design: docket-web docket-q-1b48dfcde3aab859 0126ff0c7fbeca35f8db8e0bbd0944833600759de67aa5ec7a753ccc007890fc Wrap
Visual change: docket-web/graph-map-1198-narrow-dark: Graph epic cards in a narrow pane; the close confirmation wraps inside its card with Confirm and Cancel below, long titles wrap in full, and the Active card's ID and copy icon sit on the counts line.
Visual change: docket-web/graph-map-1198-split-dark: the same cards in the split desk, dark.
Visual change: docket-web/graph-map-1198-split-light: the same cards in the split desk, light.
Visual change: docket-web/graph-map-658-dark: the same cards in a 658px window, dark.
Visual change: docket-web/graph-map-658-light: the same cards in a 658px window, light.

The owner's pick, Wrap. Since docket-b1a the close confirmation was a bare child of a wrapping row with no minimum-width box, so it ran past the card's edge.

```diff
 Shell::finished_controls
-  row(flex-wrap): "Close epic? Undo reopens…"  Confirm  Cancel
+  div(w_full, min_w_0): "Close epic? Undo reopens…"   (wraps)
+  row: Confirm  Cancel
 graph_tile (Active)
-  counts
-  ID  Copy number            (own line)
+  counts · …            ID [copy icon]
 graph_tile (Finished)
   title (wraps in full)  (n) top-aligned
   ID
 Overview::columns: 1 below 600px, 2 from 600, 3 from 900, 4 from 1200 (Board stays 1)
```

Copy icon reveal: it shows on the highlighted, hovered or focused epic. Before this, it relied on GPUI group hover alone, and a real pointer in a headless sway showed no icon on the hovered card; now the reveal follows the window's own state.

## Evidence

Captured: 453743d6434c5a369d2aeb4b9cf9c73bd67c987b a3f2dd6ffa99c1dd1cde473d3abe14c2e6063c1a

Whole-window renders of a made-up harbor repo (the approved state set in memory in the test harness, no Go files on disk).

- `graph_card_text_stays_inside_card_in_narrow_panes`: at pane widths 536, 658 and 767 the confirmation, long titles and buttons stay inside their card. It failed first (confirmation 292px in a 246px card).
- `copy_reveal_follows_highlight_hover_and_focus`: arrow-highlighting an epic still shows its copy icon, as before.
- Real pointer in a headless sway with a scratch window: hovering the Active card shows the copy icon.
- Not checked on the Mac. The owner saw a title cut by the card's bottom and a horizontal scroll on work_mac, which Linux never reproduced; the wrapping box and the bounds test address both, and a Mac check should confirm.
- Small difference from the picture: under the pointer the copy icon has a light outline (its hover state); the picture shows the icon without it.
- Full gate recorded with closeout at the head.

## Merge Danger

**Door:** two-way

**Blast Radius:** Graph epic cards

Column floors change for every Graph map: a window that showed 2 columns at 560px now shows 1.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
