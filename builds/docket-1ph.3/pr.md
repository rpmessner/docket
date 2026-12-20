## Summary

Tickets: docket-1ph.3
Design: None: nothing a user sees changes.

The window's three owner actions now go through one shared core seam, so the coming phone inbox can't take a weaker path.

```diff
 window
-  answer question      → window-side validation → question writer → notice
-  step Done/Cannot do  → window-side validation → step writer → notice
-  Approve pull         → window-side live checks → receipt writer
+  answer / step outcome / Approve → docket_core::owner_ops
+    owner_ops: validation + existing guarded writers + live evidence check
+               (under the existing publication locks) + notice after save
 window keeps: selection, drafts, pictures, delivery feedback
```

The repeat-answer option from #458 uses the same operation. Receipt formats, the merge verdict and window behavior are unchanged. The phone interface itself is later work (1ph.4 onward).

## Evidence

- **Before:** the seam tests failed first: Open instead of Answered, Open instead of Done, and a moved head accepted.
- **After:** the 3 seam tests pass, checking the written records, that an undelivered notice doesn't undo the answer, and that a moved head or live conflict writes no receipt. All 164 window wake tests and 53 pull tests pass, and no existing test expectation changed. The verify-merge fixture run found zero discrepancies (79 receipt cases, 5 carry cases).
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at e11f3780 on base 1b77418e.
- Nothing to try by hand: the window behaves as before.

## Merge Danger

**Door:** two-way

**Blast Radius:** owner-actions

Every answer, step outcome and Approve now runs through the moved code, so a regression would show there first. The writers still get the original snapshot or full head, and the unchanged receipt and window tests cover duplicate writes and notice retry.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
