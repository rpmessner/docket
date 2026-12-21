## Summary

Tickets: docket-p9m.16
Design: None: nothing a user sees changes.

The typed merge verdict (personal and prototyping projects) now reads the gate and review checks that skills records at each head, not only the build→review and review→publish stage moves. A gate rerun, a fix round or a skipped review no longer leaves a personal or prototyping pull request reading `missing`.

```diff
 typed verdict for pull P at head H
-  gate evidence  = build→review move at H
-  review evidence = review→publish move at H
+  gate   = latest gate check at H     (pass, or fail cancels)
+  review = latest review check at H   (pass, or findings / sent-back cancels)
+  no check at H → fall back to the legacy stage moves
+  gate pass with tested ≠ H → counts only if Git proves sk-mar's carry:
+    clean base merges back to tested, tree intact, last commit touches publish documents only
   personal   needs gate + clean review
   prototyping needs gate
```

Checks recorded for other heads never count. Production verdicts, guards, owner approval precedence and `docket pull show` JSON are unchanged.

## Evidence

- **Before:** `personal_pull_uses_head_checks` (a fix round, then try-it, with check entries at the final head) returned `missing`, not `type_personal`. Before the carry check, the `carried_gate` cases showed false approvals for a tree-changing merge, code inside the documents commit, and a missing tested commit.
- **After:** all 49 receipt tests pass. They cover the latest same-head failures and recoveries, off-head entries, skipped review, cached loop records, a verified carried gate and byte-for-byte production output. The carry fixtures use real Git commits.
- The verify-merge run found zero discrepancies (79 receipt cases, 5 carry cases, 441 file sets, 137 command checks), with the p9m.15 live-base check for carried owner approvals preserved.
- Gates `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` and `python3 -B -m unittest discover -s .agents/skills/verify-merge` exit 0 at 82c2cfa1 on base 3abd2c9b.
- Nothing to try by hand: it only changes what `docket pull show` answers for personal and prototyping projects.
- Known gap, routed to skills: the producer writes no review check on try-it → publish, so a documents commit that moves the head after try-it still reads `missing` until skills records it.

## Merge Danger

**Door:** two-way

**Blast Radius:** merge-verdict

A wrong reading could let a personal or prototyping pull request merge without Approve. The carry proof fails closed on missing objects, and production answers are byte-for-byte unchanged. Reverting restores the stage-move-only reading.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
