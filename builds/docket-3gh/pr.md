## Summary

Tickets: docket-3gh
Design: docket-3gh docket-q-05242dbf286408f6 45786ce5e2717fd9d445c349398fde48fe8b148a72e9d2d9433ff044f3dacf86 Map section
Visual change: docket-3gh/ledger-wide-dark: Work approvals puts approved work with a named map under its own Map section, between In hand and Stuck, showing the ticket title and map name (1198, dark).
Visual change: docket-3gh/ledger-wide-light: the same at 1198, light.
Visual change: docket-3gh/ledger-narrow-dark: the same at 658, dark.
Visual change: docket-3gh/ledger-narrow-light: the same at 658, light.

```diff
 Work approvals · Approved 3
   In hand 1
+  Map 1
+    Compare towpath entry points
+    Canal Access Map
   Stuck · nobody on it
-    Compare towpath entry points   Nothing is working on this
     Verify bridge opening hours    Nothing is working on this
```

Which section a ticket lands in doesn't depend on the window width: below 610 px the same Map row shows. Far work, work whose map is missing, and slot accounting are unchanged.

## Evidence

Made-up data, native window, 1198×820 and 658×820, both themes. Each after's ledger area matches the picked Map section picture with zero differing pixels.

Captured: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc 1a52ad317ad9305767490274a4e5aea28dbb7f0d

- **Before:** `named_map_work_has_its_own_approval_group` failed on the tip: "named map work is rendered under Stuck".
  **After:** all 9 ledger tests pass, covering section order, title and map name, counts, and both compact and wide layouts.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at 1a52ad31 on base 9d4c274f.

## Merge Danger

**Door:** two-way

**Blast Radius:** Work approvals

Display only. d9w (building) folds Work approvals into Needs you and carries this section over.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
