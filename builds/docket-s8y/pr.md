## Summary

Tickets: docket-s8y
Design: Specified: the owner described the look

> the outlines on the board tab under finished can still cause text to reflow inside, a lot of these hover icons that come in are causing reflow app-wide, we should probably account for them in the base layout

Visual change: docket-s8y/hover-finished-1198-dark-rest: Finished card at rest: room kept for the hover icon
Visual change: docket-s8y/hover-finished-1198-dark-hover: Finished card hovered: icon and outline appear, nothing moves
Visual change: docket-s8y/hover-timeline-1198-dark-rest: Timeline row at rest: room kept for the hover icon
Visual change: docket-s8y/hover-timeline-1198-dark-hover: Timeline row hovered: icon and outline appear, nothing moves
Visual change: docket-s8y/hover-finished-658-light-rest: Finished card at rest: room kept for the hover icon
Visual change: docket-s8y/hover-finished-658-light-hover: Finished card hovered: icon and outline appear, nothing moves
Visual change: docket-s8y/hover-timeline-658-light-rest: Timeline row at rest: room kept for the hover icon
Visual change: docket-s8y/hover-timeline-658-light-hover: Timeline row hovered: icon and outline appear, nothing moves

Space for hover-revealed icons and outlines is now part of the base layout, so hovering never reflows text. That covers the Board's Finished card, list rows, timeline rows, the reader header, pull request cards and the top-bar chips.

```diff
 row(content, hover_icons)
-  if hovered: insert icons (text reflows)
+  always reserve icon slots; icons fade in on hover (opacity only)
-  outline adds border width on hover
+  outline is always laid out; only its colour changes on hover
```

## Evidence

Captured: 41e73bb4dc575b4dbfd523a2adbb855dc0ea7642 433b2c23deaeacec7ad7c423afdf3e856d408b69

- **Real hover:** the build drove a real window with a virtual pointer in its own headless sway, using made-up data. Befores are built at the tip and afters at the head.
- **Before:**
  - at 658, hovering the Finished card wraps its title and grows the card;
  - at 1198 it pushes `demo-1` aside;
  - timeline titles shorten on hover.
- **After:** rest and hover have the same layout in every case.
- **Costs of reserving the space**, visible at rest:
  - at 658 the Finished card's title wraps at rest, so the card is one line taller;
  - timeline titles are cut earlier;
  - Board cards show a gap where the copy icon appears.
- **Tests:** bounds tests cover the six row kinds; each row's box is identical at rest and hovered.
- **Gate:** the full gate is recorded with closeout.
- **Static views:** the board, timeline and list at rest are in the build's evidence folder. They're not embedded, because of the 16-picture limit.

## Merge Danger

**Door:** two-way

**Blast Radius:** row layout

Rows lose a little width at rest, app-wide.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
