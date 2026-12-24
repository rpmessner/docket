## Summary

Tickets: docket-p9m.19.17
Design: None: nothing a user sees changes.

A ticket with saved worktrees from earlier attempts now gets its rebuilt build ranked as a new start. docket-nwi.15 has had Go since 2026-12-19 and sat `unclaimed` with free slots.

```diff
 replacement check (crates/docket-core/src/slots/collision/git.rs)
-  require exactly one worktree for the ticket, and read one combined HEAD
-    (nwi.15 has three: a clean prepared checkout plus two saved attempts, so this failed,
-     and the freed 2026-12-20 build kept replaying as `resume`)
+  find the worktree whose path and branch match the loop record, and read that one's HEAD
+  then combine all the ticket's worktrees for collision paths and launch-failure evidence
```

The age of the preparation and the intermittent missing pull request list were ruled out as causes. `slots/reading.rs` is untouched. Collision admission is unchanged: a sibling worktree can't prove a preparation, because the path and branch must match the same readable checkout.

## Evidence

- **Before:** the new test `a_build_prepared_with_two_saved_worktrees_gets_a_new_grant` adds a clean replacement beside two saved worktrees, after a freed `resume`. It failed on the base with `granted: []`, `free: 2`, `unclaimed: 1`, even with a working pull request list.
  **After:** the same read grants `new`, and `slot redeem … new` succeeds. The saved edit stays in the footprint, and prose-only intent stays unknown.
- **Suite:** all 90 slot tests pass, including p9m.19.16's replacement, mismatched-checkout, live fix-round and report-only resume tests.
- **Gate:** the collision checks and `scripts/gate.sh` pass at a9036d70.
- **Not verified:** the live retry of nwi.15 after install. Once installed, it should read `new` and show `held_by` its collision blockers until they merge.

## Merge Danger

**Door:** two-way

**Blast Radius:** slot-ranking

The journal format, the slot state machine and the CLI fields are unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
