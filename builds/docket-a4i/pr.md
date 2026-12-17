## Summary

Tickets: docket-a4i

Design: None: wording only.

```diff
 docket repo request → next
-  The owner sees 'Review NAME' in the docket window's repo row.
+  The owner sees 'Review NAME' in the docket window, right of the machine tabs on the Local tab.
```

The same correction in the CLI skill text, the README onboarding section and the spec. The button is drawn right of the machine tabs, and only while Local is selected.

## Evidence

- **Before:** the owner couldn't find the button from "repo row" (reported by the dotfiles coordinator, 2026-12-17).
- **After:** `onboarding` test expects the new text and passes; full gate at publish.

## Merge Danger

**Door:** two-way

**Blast Radius:** wording

🤖 Generated with [Claude Code](https://claude.com/claude-code)
