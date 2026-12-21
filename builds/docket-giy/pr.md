## Summary

Tickets: docket-giy

Design: None: nothing a user sees changes.

On the Inbox tab, after choosing Saved or Dismissed, clicking Inbox did nothing. `kit::choice` used its label as the element id, so the Inbox folder button had the same id, "Inbox", as the outer Inbox tab.

```diff
 kit::choice(label, active, ...)
-  id = label                    // "Inbox" collides with the Inbox tab
+kit::choice(id, label, active, ...)   // explicit id, like kit::primary and the rest
 mail_filters
+  mail-folder-inbox · mail-folder-saved · mail-folder-dismissed
 list sort, compare mode: given their own ids too
```

## Try it

Inbox tab: click Saved, then Inbox. The inbox list comes back and Inbox shows selected. Same from Dismissed.

## Evidence

- **Before:** `input_tests::messages::inbox_folder_reselect` failed: "clicking Inbox folder after Saved should return to Folder::Inbox".
- **After:** it passes at 658 and 1198 with real clicks (Saved → Inbox, Dismissed → Inbox); `input_tests::messages` and `input_tests::kit` 18 passed.
- `scripts/gate.sh` passed at cdc244fa.

## Merge Danger

**Door:** two-way

**Blast Radius:** choice buttons

Every `kit::choice` caller now passes an id; looks unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
