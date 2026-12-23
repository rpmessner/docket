## Summary

Tickets: docket-p9m.19.16
Design: None: nothing a user sees changes.

A ticket that gets a fresh build after an earlier one was retired or abandoned is ranked as a new start, so it's granted like any other new build. Before, it was ranked as the old build's `fix_round` or `resume`, and the launcher's `new` never matched: foreman's fm-0v5.8 and docket-nwi.15 waited with free slots.

```diff
 slot reader, a ticket with an earlier build
-  ranked as that build's fix_round / resume, with its old footprint
+  verified replacement checkout (matches the recorded preparation, earlier build in the journal)
+    -> job new; the old build's same-target history is excluded; other targets' claims kept
   live fix round, resume of the current build, already-redeemed launch   (unchanged)
```

Admission policy is unchanged. The clean replacement checkout's Git diff is complete and empty, but a prose-only ticket's footprint stays unknown. Collision spec decision 2 says "A section that is only prose is unknown", and decision 3 says "An unknown candidate alone may start". So fm-0v5.8's shape gets a `new` grant with `blockers: []`, and nwi.15 no longer carries its abandoned attempt's paths.

## Evidence

- **Before:** `a_build_prepared_after…` failed both shapes: free slots, but no usable `new` grant.
- **After:**
  - All 75 slots tests pass.
  - Both replacements redeem as `new`, and a later same-terminal fix round stays `fix_round`.
  - Covered: a mismatched checkout, a late revocation, a report-only resume (a regression found and fixed in review), and two unknown candidates on one target.
  - The collision check and the gate pass at the head.
- **Not verified:** recovery of the two real waiting tickets after install.

## Merge Danger

**Door:** two-way

**Blast Radius:** slot-ranking

The journal schema is unchanged. A replacement must match the recorded Git checkout and have evidence of an earlier build.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
