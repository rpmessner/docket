## Summary

On the Graph, a blocked card's "unblocks N" label is whole again: it moves to the right end of the title line (option B). It used to sit between the ID and the status word and was cut to "locks 2".

```diff
 card top line:    ID · go label / in review · status word
-                  ... "unblocks N" squeezed in, clipped from the left
 card title line:  title (shortens with …)
+                  "unblocks N", muted, right-aligned, never shortened
 compact card (no title line): label stays in the top line, as before
```

The label keeps today's rules: hidden under 155 px card width, in review, Closed, Building, or when nothing is unblocked. Card size and positions don't change.

Tickets: docket-t9p
Design: docket-t9p docket-q-bc1bca40da463329 3c03017755fb5ccf8e77c54d0f5ab0eae496bb5a5b758ec8302dc8b44787fdf7 B: label on the title line (mockup)
Visual change: docket-t9p/card-wide: blocked cards show "unblocks N" whole on the title line, docket-n0r graph at 1600 light
Visual change: docket-t9p/header-closeup: the same card tops at 2x

## Try it

Open the Graph on docket-n0r at a normal zoom. The blocked cards docket-n0r.3, .4 and .5 read "unblocks 2", "unblocks 1" and "unblocks 4" at the right end of their title line, and their IDs and "Blocked" are whole.

## Evidence

Scratch copy of docket's tickets, docket-n0r graph, 1600x900 light, 100% zoom. Before is a build of main, after is this branch.

Captured: 4ec87cbd106159d0ea6c55792b26993bea784f27 982819fbc587005eaa506c278049dd38d2d1a7d6

Tests (`input_tests/graph_unblocks.rs`):
- `unblocks_label_sits_whole_on_the_title_line`: the ID is as wide as on an unlabelled card, and the label sits below the ID line, at the card's right end, with the title ending before it. Failed before the change, when the label rendered 23 px wide.
- `unblocks_label_keeps_its_hide_rules`: no label on a Closed card, on a card that unblocks nothing, or at the narrow Fit zoom.

Not tested: compact cards. A card that short only appears below about 46% zoom, where the 155 px rule already hides the label.

## Merge Danger

**Door:** two-way

**Blast Radius:** graph-cards

🤖 Generated with [Claude Code](https://claude.com/claude-code)
