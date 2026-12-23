## Summary

Tickets: docket-w5n
Design: None: nothing a user sees changes.

On a Mac, a two-finger right-click on a List row sometimes closed its menu at once. The trackpad sends a tiny scroll alongside the click, and any scroll outside the menu dismissed it.

```diff
 popup: scroll outside the menu
-  any scroll -> dismiss
+  precise scroll moving < 1 logical px on both axes -> ignored
+  >= 1 px on either axis, or a line-based wheel     -> dismiss at once (unchanged)
```

A movement threshold, unlike a grace period, doesn't block a deliberate scroll just after opening. Menu placement, look and clicks are unchanged.

## Try it

After installing on the Mac, open List and two-finger click about 20 times across several rows, including near the Age and Changed columns and the bottom rows. Each menu should stay open until you pick an item or click away. Then reopen one and deliberately two-finger scroll outside it: it should close at once.

## Evidence

- **Before:** the window input test opened the List row menu near the right edge and sent a precise `(0.25, -0.5)` px scroll at the click point. It failed: `subpixel scroll dismissed the List row menu`.
- **After:**
  - The same test passes, and so do all 49 menu tests.
  - Covered: an immediate outside scroll, the signed 1 px boundary, and a line-based wheel.
  - The gate passed at the head.
- **Not verified:** a real Mac trackpad; the owner checks that after install.

## Merge Danger

**Door:** two-way

**Blast Radius:** context-menus

Only scroll dismissal changes: under a pixel of precise scroll no longer closes a popup menu.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
