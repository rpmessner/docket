## Summary

Tickets: docket-v2q.6

Design: None: nothing a user sees changes.

Merging 305 (far tab pictures) and 318 (Lettered grid) together broke the work branch, though each passed alone. Clicking a loaded picture in a design question's grid on another machine's tab did nothing, and `design_grid` went over clippy's line limit.

```diff
 grid preview click (loaded picture)
-  318: own listener -> show_design()   (far tab: no gallery selected yet -> grid stays)
+  shares the tile's listener: far -> open_far_image() selects the gallery; local -> show_design()
 design_grid
-  106 lines
+  missing-picture cell split into its own function
```

## Evidence

- **Before:** a real GPUI click on `Wind/Bars-after.png` on the far tab left the grid on screen; `far_named_grid` failed ("missing Paired").
- **After:** at 658 and 1198 the click opens the viewer → Paired → Shared Before beside the Bars after → Close → Pick B → Sent. All 14 design input tests pass.
- `scripts/gate.sh` exited 0 (window 669 passed).

## Merge Danger

**Door:** two-way

**Blast Radius:** far tab

Every waiting build inherits these two failures from the tip until this merges.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
