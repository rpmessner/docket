## Summary

Tickets: docket-xg4.45
Design: docket-xg4.45 docket-q-e6c51969b9e53bab fda12e21b80265e741e5bef836e93067a910d5784f5f840a6b2236811d98d7fe Any of its content shows
Visual change: docket-xg4.45/end-658-light: The footer reads Showing 8–10 of 10 when only rows 8–10 are visible.
Visual change: docket-xg4.45/middle-658-light: The footer reads Showing 4–7 of 10 when rows 4 and 7 are partly visible.
Visual change: docket-xg4.45/end-1198-dark: The footer reads Showing 8–10 of 10 when only rows 8–10 are visible.
Visual change: docket-xg4.45/middle-1198-dark: The footer reads Showing 4–7 of 10 when rows 4 and 7 are partly visible.

The range label under the pull request Pictures list now counts a row when any of its card shows. Padding alone no longer counts. The wording, the layout and which pictures load are unchanged.

```diff
 footer range (crates/docket-window/src/pulls/images/browser/list.rs)
   first, last = GPUI's virtual row range
+  if only the first row's bottom gutter is visible, start from the next row
+    (same gutter length as the row layout)
```

## Try it

Open a pull request with ten Pictures changes, at the pictured window size, and scroll to the end. Only rows 8–10 show, and the footer reads `Showing 8–10 of 10` (it used to read 7–10). Scroll partway back: a cut-off card counts until its last visible pixel is gone.

## Evidence

- **Before:** three new window tests failed on the base. At the end the footer showed `7–10` instead of `8–10`. Scrolled into row 4's gutter, it showed `4–7` instead of `5–7`, and the one-pixel boundary test failed on the same gutter-only count.
  **After:** all four `marked_pull::many_pictures::` tests pass. The boundary test also caught a deliberate change that counted a row touching the edge with no card visible.
- **Captures:** made-up 10-row data in private headless Sway, cropped to the list and footer. `magick compare -metric AE` finds 0 differing pixels against the picked pictures for all four Before and After captures.
- **Gate:** `scripts/gate.sh` passes at 57eda88e.

Captured: 679b574191c8939b34a607dca786712578865c73 552a1904b947a7c7253869bfeb8e132511347129

## Merge Danger

**Door:** two-way

**Blast Radius:** footer-label

Only the numbers in one label change.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
