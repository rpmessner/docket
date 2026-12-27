## Summary

```diff
 rich_content (steps/rich.rs), exactly one intro note and no pictures
   row: [N actions] badge + note
-    note: plain div, full one-line width -> paints past the card
+    note: at most the row's width -> wraps inside the card
```

Tickets: docket-m0e
Design: Specified: the owner described the look
Visual change: docket-m0e/long-note: a long intro note on a step card wraps inside the card

On a step card with numbered actions, a single long intro note ran past the card's right edge and couldn't be read (seen on a 192-character note). Two or more notes already went through `annotate` and wrapped. Short notes still sit beside the action count; nothing else on the card moves, apart from the card growing for the wrapped lines.

## Evidence

- **Before:** the new `step_intro_wraps_inside_card` tests failed with `Intro note ... extends outside the card` for both callers (local step list and the remote step with a gallery).
- **After:** all nine `input_tests::wake::steps::rich` tests pass, checking character positions and line count at 658 and 1198 px and that a short note stays beside the badge. Captures of a made-up step in the Review desk, private headless Sway, dark, at 658 px (table) and 1440 px (below). `scripts/gate.sh` passed at the pinned head.

Captured: d02f13f66a3dc0b55b537eb8b63d813c083ed621 0facbc79a2d31efca40fa5d309c570e84896ef60

Nothing to try beyond the pictures unless a step with a long note is open.

## Merge Danger

**Door:** two-way

**Blast Radius:** tiny

One width constraint in one layout branch.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
