## Summary

Tickets: docket-xg4.40
Design: docket-xg4.40 docket-q-6ea17846fd9293da eba3a0500a3dbc3397db4d1e96b4c0e9a8f9763191b7191efbddc98bfa07e534 Dot over Local
Visual change: docket-xg4.40/dark-tabs: with remote machines listed, the revision-mismatch dot is drawn whole above Local's top-right corner instead of half hidden above the last machine tab (1198 dark).
Visual change: docket-xg4.40/light-tabs: the same at 658 light.
Visual change: docket-xg4.40/dark-context: the whole window at 1198 dark, showing where the dot now sits.
Visual change: docket-xg4.40/light-context: the whole window at 658 light.

The revision-mismatch dot was anchored to the group that holds every machine tab, so remote tabs moved it to the far end and painted over it. It is now anchored to a wrapper around the Local tab alone.

```diff
 machine tabs (group)
-  relative anchor = the whole group
-    Local tab
-    remote tabs...
-    revision dot, revision card      <- right edge of the last remote tab
+  Local wrapper (relative anchor)
+    Local tab
+    revision dot, revision card      <- Local's top-right corner
+  remote tabs...
```

With no remote machines the tree is unchanged.

## Try it

Once this build is installed, with a revision mismatch and at least one remote machine tab: the dot sits at Local's top-right corner, and clicking it opens the revision card without switching tabs.

## Evidence

Made-up machines (`studio`, `travel-mac`) and a mismatched install receipt, native window in private headless Sway; 1198 dark and 658 light.

Captured: ebdd0daba673438d93aeee15b92ad090c3724963 bd9e0df3432707ac8bee0fcccbf748e9884bf9f2

- **Before:** the new test `revision_dot_overlaps_the_local_tab_corner_with_remote_tabs` failed at 658 wide with the dot at x=264 and Local ending at x=119.
  **After:** it passes at 658 and 1198; all 44 machine input tests pass.
- Clicking the dot opens the revision card in both themes (the extra pictures under the context rows).
- No remote machines: full-window captures before and after are identical, zero changed pixels, dark and light.
- **Differs from the pictures:** in the light tabs crop the `3+` count pill has a different tint than in the approved picture; it is the same before and after, so it comes from the capture data, not this change. The context captures also differ in one frame of the animated Building glyph.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at bd9e0df3 on base ebdd0dab. All pictures were retaken after merging `main`; the two tabs crops are pixel-identical to the earlier set.
- **Not verified:** the Relaunch to update action inside the card (unchanged by this diff); macOS.

## Merge Danger

**Door:** two-way

**Blast Radius:** machine tabs

A render-tree change in `crates/docket-window/src/machines/view.rs` only: no state, persistence or wire format. Reverting restores the old anchor.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
