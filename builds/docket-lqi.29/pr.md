## Summary

Tickets: docket-lqi.29

Design: docket-lqi.29 docket-q-c42a609b1ad7bba2 bb08574f0a240507261f1a544c5b96f7321be79264076c241aeb949b32cbddda Filled

Native Retina screenshots from a Mac showed four unfinished details. This is the Filled option you picked.

```diff
 pull request check row
-  dark: fill stops before View run, which sits in its own darker cell; light: no fill
+  one rounded fill through View run, both themes
 Answered tab
-  "(82)" as plain text
+  82 in the same count pill as the other tabs
 decisions toggle tooltip
-  drawn over the toggle
+  anchored below it (Show and Hide)
 Board zero tiles
-  visible in dark, missing in light
+  same neutral fill in both themes
```

Visual change: docket-lqi.29/checks-658-dark: each check row is one rounded fill with View run inside, dark, 658 px
Visual change: docket-lqi.29/checks-658-light: check rows gain the same fill in light, 658 px
Visual change: docket-lqi.29/desk-1198-dark: Answered count pill, tooltip below the toggle, zero tiles, dark, 1198 px
Visual change: docket-lqi.29/desk-1198-light: Answered count pill, tooltip below the toggle, zero tiles, light, 1198 px

## Evidence

Captured: 208119542c109f26312bb54967a7b2cca3d544a8 d57a49427a7797b81a3d1eab379884dea71ca04a

- Made-up project at 2× scale. All eight captures match the picked pictures with zero differing pixels.
- A rendered test moves the pointer over the toggle and checks the tooltip sits below it; a pixel test checks the check row fill reaches past View run.
- No copy or action changes. `scripts/gate.sh` exited 0 (window 656 passed).
- Not verified: a native Mac screenshot after install; captures here are offscreen.

## Merge Danger

**Door:** two-way

**Blast Radius:** styling

🤖 Generated with [Claude Code](https://claude.com/claude-code)
