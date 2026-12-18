## Summary

Tickets: docket-xg4.12
Design: docket-xg4.12 docket-q-eca4d1e665ff98d6 f06194d78b1727f6beb5ad5d17569ba2059d426037a05011f6165399409afd61 No blockers line
Visual change: docket-xg4.12/1198-dark: the reader shows one muted "No blockers" line instead of two empty sections; child rows are ruled like List with status pills in one column on the right; the actions sit on the right.
Visual change: docket-xg4.12/1198-light: the same reader in light.
Visual change: docket-xg4.12/658-dark: the same at 658; the footer actions form one cluster on the right.
Visual change: docket-xg4.12/658-light: the same at 658 in light.

The owner's pick, No blockers line. Two empty sections ("Waiting on: None", "Unblocks: None") pushed Children and Documents below the fold, and child statuses didn't line up.

```diff
 ticket reader
-  Waiting on
-    None
-  Unblocks
-    None
+  No blockers
   Children (5)
-  harbor-4k2.3 Sync kiosk cache…  [in progress]
-  harbor-4k2.4 Add holiday banner… [open]
+  harbor-4k2.3  Sync kiosk cache…              [in progress]
+  ───────────────────────────────────────────────────────────
+  harbor-4k2.4  Add holiday banner…            [open]
```

- Only empty sections collapse; a ticket with blockers shows them as before, ruled the same way, with bracketed counts.
- The far reader shares the approval footer and gets the same right-aligned actions.

## Evidence

Captured: fe504ca89e4171a9001da7495a578106c9684821 9a077af8d7ac0a478c26b55230c67baab43da141

Made-up project (harbor), dark and light, 658 and 1198.

- Window tests (`input_tests/reader_empty`, 6): the empty case shows one line, a ticket with blockers keeps its sections, pills line up on the right, and the footer actions are right-aligned at both widths. The existing reader, approval and far-machine tests pass.
- Full gate recorded with closeout at the head. One earlier run hit a flaky parking test, filed separately as docket-g33.

## Merge Danger

**Door:** two-way

**Blast Radius:** reader

Layout of the local and far reader only.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
