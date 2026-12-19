## Summary

Tickets: docket-vfg
Design: Specified: the owner described the look

> it'd be nice if these semi-circle icons spun like the herdr ones do

Visual change: docket-vfg/board-0: Building glyph turn frame at 0 ms (board)
Visual change: docket-vfg/board-200: Building glyph turn frame at 200 ms (board)
Visual change: docket-vfg/board-400: Building glyph turn frame at 400 ms (board)
Visual change: docket-vfg/board-600: Building glyph turn frame at 600 ms (board)
Visual change: docket-vfg/board-reduced: Building glyph stays still under reduced motion (board)
Visual change: docket-vfg/list-0: Building glyph turn frame at 0 ms (list)
Visual change: docket-vfg/list-200: Building glyph turn frame at 200 ms (list)
Visual change: docket-vfg/list-400: Building glyph turn frame at 400 ms (list)
Visual change: docket-vfg/list-600: Building glyph turn frame at 600 ms (list)
Visual change: docket-vfg/list-reduced: Building glyph stays still under reduced motion (list)
Visual change: docket-vfg/graph-0: Building glyph turn frame at 0 ms (graph)
Visual change: docket-vfg/graph-200: Building glyph turn frame at 200 ms (graph)
Visual change: docket-vfg/graph-400: Building glyph turn frame at 400 ms (graph)
Visual change: docket-vfg/graph-600: Building glyph turn frame at 600 ms (graph)
Visual change: docket-vfg/graph-reduced: Building glyph stays still under reduced motion (graph)
Visual change: docket-vfg/allprojects-0: Building glyph turn frame at 0 ms (allprojects)
Visual change: docket-vfg/allprojects-200: Building glyph turn frame at 200 ms (allprojects)
Visual change: docket-vfg/allprojects-400: Building glyph turn frame at 400 ms (allprojects)
Visual change: docket-vfg/allprojects-600: Building glyph turn frame at 600 ms (allprojects)
Visual change: docket-vfg/allprojects-reduced: Building glyph stays still under reduced motion (allprojects)

The yellow Building glyph turns once every 800 ms wherever docket draws it: Board lanes, List rows, Graph nodes, All projects lanes, and the Active epics header. With reduced motion it stays still.

```diff
 state_mark_sized(state, size)
   Building =>
-    svg(half circle)
+    svg(half circle)
+      .with_timed_transformation(turn every BUILDING_TURN = 800 ms)
+      .with_max_fps(8)        # owner pick, docket-q-03c6385457095eb4
+      unless reduced motion
```

gpui turns the painted sprite in its frame loop, so layout and the glyph's box never change.

## Evidence

Captured: 5cf1ebd33cd9c206b39aa89dd656e4e6031d1427 3ef4a38017ff030f52320958cc2a1bcfb72d117c

- **Real window:** `docket ui` ran in a headless sway, so gpui's frame loop runs, on a scratch repo with made-up data and ten Building tickets. Changed bytes, frame 0 against 400 ms:

  | View | After | Before | Reduced vs before |
  |---|---|---|---|
  | Board lanes | 105,537 | 0 | 0 |
  | List | 134,953 | 0 | 0 |
  | All projects | 76,276 | 0 | 0 |
  | Graph glyph column | 73 px | 9 px (breath noise) | 15 px |

- **Idle CPU:** one docket process, 60 s from `/proc/<pid>/stat`, as % of one core:

  | Case | CPU |
  |---|---|
  | 10 glyphs spinning, visible | 16.7% |
  | Reduced motion | 4.9% |
  | Before this change | 4.8% |
  | Spinning, window hidden | 0.37% |

  This is within the cost you accepted when you picked 8 fps (27% against 7.9% then).
- **Test:** `building_glyph_turns_without_moving_its_box` covers box stability and reduced motion.
- **Not verified or not done:**
  - **Herdr's speed:** 800 ms is pi's spinner period. Herdr's own indicator wasn't measured, because a scratch Herdr never listed the working agent in its sidebar.
  - **Scrolled-out glyphs:** by reading gpui, a glyph scrolled out of view probably keeps the window presenting. This wasn't measured.
  - **Timeline:** rows show Building as coloured text with no glyph, so nothing spins there, as decided.

## Merge Danger

**Door:** two-way

**Blast Radius:** window CPU

While any Building glyph is visible, the window repaints at up to 8 fps. A hidden window stops repainting.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
