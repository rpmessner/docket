## Summary

Tickets: docket-pos

Design: docket-pos docket-q-f6e6535cd57b0533 ab16e4240c031d67f7f7ac018b659e780799cd2c0257021f42dc9f2a4e4b66be Lettered

With long option names, a design question's Pick buttons spilled their labels over each other and past the card (seen on the Mac). This is Lettered, the option you picked.

```diff
 design question grid
-  heading: name            button: "Pick <full name>" on one line (spills)
+  heading: "A · name"      button: "Pick A", one line, inside the card at any width
-  hovered thumbnail loses its rounded dark tile
+  rounded dark tile at rest, hover and focus (separate hover and focus outlines)
-  wide, short pictures shrink to a strip
+  readable magnified crop
```

Visual change: docket-pos/658-dark-hover: lettered Pick buttons stay apart inside the card; hovered thumbnail keeps its rounded tile, dark, 658 px
Visual change: docket-pos/658-light-rest: lettered headings and buttons with long names, light, 658 px
Visual change: docket-pos/1198-dark-rest: lettered grid at full width, dark, 1198 px
Visual change: docket-pos/1198-light-focus: focused thumbnail keeps its rounded tile with a focus outline, light, 1198 px

## Evidence

Captured: 208119542c109f26312bb54967a7b2cca3d544a8 4aed4146777d5698393f85a318a64f1e6e045b20

- Made-up question with two 35-character names. **Before:** the 658 capture shows overlapping labels and a square hover fill. **After:** matches the picked pictures with zero differing pixels outside the question ID.
- Four rendered tests failed before the change. A two-option test checks both buttons stay inside the card and apart at 658 and 1198, then picks B and reads back the full option name.
- Picking still records the full option key. `scripts/gate.sh` exited 0.
- Not verified: native Mac rendering; the owner saw the bug there.

## Merge Danger

**Door:** two-way

**Blast Radius:** styling

🤖 Generated with [Claude Code](https://claude.com/claude-code)
