## Summary

Tickets: docket-vyq

Design: Specified: the owner described the look

You asked for "a little more daylight between the expand button and the description in the work approvals". The title in a Needs your decision card now starts 8 px past the chevron, the same gap the window uses between a step's checkbox and its label.

```diff
 Work approvals > Needs your decision card
-  [chevron]Title
+  [chevron]  Title          (8 px, shared control-to-label gap)
   ID, status, buttons and the expanded description stay where they were
```

Visual change: docket-vyq/one-line-658-dark: the collapsed title now sits clear of the expand button, dark, 658 px
Visual change: docket-vyq/wrapped-1198-light: all three lines of a wrapped title start beside the button; the description below keeps its left edge, light, 1198 px

## Evidence

Captured: 208119542c109f26312bb54967a7b2cca3d544a8 6d6184ba6af4e7fb45bdab1387d4cda531f79b0f

- Made-up rail tickets. **Before:** the button ended and the title started at the same x (53 / 824); the new layout test failed. **After:** the title starts at x 61 / 832; the test passes.
- Checked 16 captures (one and three lines × 658 and 1198 × light and dark × collapsed and expanded): nothing outside the title moved.
- `scripts/gate.sh` exited 0.

## Merge Danger

**Door:** two-way

**Blast Radius:** styling

🤖 Generated with [Claude Code](https://claude.com/claude-code)
