## Summary

Tickets: docket-xg4.32

On macOS at 2x, the fitting Questions list settled 1.5 px taller than its pane. The cue treated any overflow as scrollable, so it drew the bottom handle on a list that fits, and the Mac window test `overflowing_list_shows_bottom_handle_and_fitting_questions_shows_none` failed every run.

```diff
+const MIN_OVERFLOW: u32 = 2; // overflow below this is rounding, not content

 edges(max_y, offset_y)
-  if max_y == 0
+  if max_y < MIN_OVERFLOW
     no top or bottom cue
```

## Evidence

- Diagnosis on work_mac at a8b2132e, with made-up data: Questions viewport 407 x 565 px, settled `max_offset().y` 1.5 px (content 566.5 px), rounded to 1, so `edges(1, 0)` drew the bottom handle. The overflowing List case has 264 to 411.5 px of overflow and keeps its cue.
- New unit test `sub_pixel_overflow_counts_as_fitting`: failed before the fix, passes after. Scroll cue unit and window input tests pass on Linux (8 of 8).
- Full gate recorded with closeout at the head.

**Not verified:** the full Mac check at this head; the work_mac session runs `scripts/mac/check.sh --full` here before merge.

## Merge Danger

**Door:** two-way

**Blast Radius:** scroll cue

A pane that genuinely overflows by 1 px no longer shows a cue; a 1 px scroll isn't worth one.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
