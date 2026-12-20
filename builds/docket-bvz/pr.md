## Summary

Tickets: docket-bvz
Design: None: nothing a user sees changes.

In the Results tab's review comment box, the keyboard now works without the mouse.

```diff
 review comment composer (editor focused)
+  Esc         cancel, unsaved (same path as Cancel); the ticket view stays open
+  Ctrl-Enter  save (same path as Save comment)
   Enter       new line (unchanged)
 window root Esc (Close)
+  steps aside while the composer editor has focus
```

The listener runs in the capture phase, because the editor's own handler turns Enter into a new line before a bubbling listener would see Ctrl-Enter.

## Evidence

- **Red, then green at the window's seam:**
  - Esc cancels unsaved (before: Esc closed the ticket view).
  - Ctrl-Enter saves like Save comment (before: it added a new line).
  - Plain Enter still adds a line.
- **Not verified:** nobody has tried it in a live window. The brief set no browser checks.
- **Gate:** the full gate is recorded with closeout.

## Merge Danger

**Door:** two-way

**Blast Radius:** one composer

- **Esc outside the editor:** with focus elsewhere, for example after tabbing to a button, Esc still closes the ticket, as before.
- **Mac:** Cmd-Enter isn't handled; the ticket asked for Ctrl-Enter.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
