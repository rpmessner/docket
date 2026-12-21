## Summary

Tickets: docket-xg4.13
Design: docket-xg4.13 docket-q-a9f34aa5fa590ddf e9531281c697e9440e280bb5576487f18b7fcfb002a46fffe73cb82e8f3a85ba Aligned
Visual change: docket-xg4.13/board-658-dark: every Board section heading starts on the Board's outer left edge, under the All chip (658, dark).
Visual change: docket-xg4.13/board-658-light: the same at 658, light.
Visual change: docket-xg4.13/board-and-pr-1198-dark: Board headings aligned, and the pull request card's controls share one 16 px right inset (1198, dark).
Visual change: docket-xg4.13/board-and-pr-1198-light: the same at 1198, light.
Visual change: docket-xg4.13/pr-658-dark: the pull request card's controls at 658, dark.
Visual change: docket-xg4.13/pr-658-light: the same at 658, light.

```diff
 Board section headings, left edge (px, 658)
-  31 31 31 23 31
+  23 23 23 23 23
 pull request card controls, right inset (px): Pictures, Changes, receipt
-  12 20 12
+  16 16 16
```

Copy, section order, card height (243 px both sides) and actions are unchanged.

## Evidence

Made-up data, native window in headless Sway, 1198 split and 658 single panes, dark and light.

Captured: c22fcdb2ff331906118d90556d1d5f88254671a4 e3b7921291b073b5076b66bf2212bc2d8044baba

- **Before:** `board_section_headings_share_the_outer_left_edge` measured `[31,31,31,23,31]` against `[23;5]`; `ready_pull_card_controls_share_a_sixteen_pixel_right_inset` measured `[12,20,12]` against `[16;3]`.
  **After:** both pass. The first gate caught the approval text a fraction of a pixel short at minimum width; the controls now shift without losing width.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at e3b79212 on base c22fcdb2. The one conflict (board.rs) kept the shared status labels and this change's right-only status padding; the new Finished heading in Ruled list lost its left inset to match.

## Merge Danger

**Door:** two-way

**Blast Radius:** Board and pull request card edges

#446 (xg4.28) adds its own 8 px indent to the Finished heading; whichever merges second drops it. xg4.35 (held) trims the empty band under the card's action row.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
