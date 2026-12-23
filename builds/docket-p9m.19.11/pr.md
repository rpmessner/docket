## Summary

A launcher that reports a launch failed after its build had already edited files can no longer free those files for another ticket.

```diff
 docket slot launch-failed TICKET
   no live terminal for the launch
-    -> ticket back to Waiting, claim dropped
+    worktree clean and at its base -> ticket back to Waiting, claim dropped
+    worktree dirty or past its base -> refused, naming the worktree; the claim stays
```

The check reuses the checkout evidence docket already reads, so nothing new runs under the machine lock. The formal check now requires exclusion in `a_late_launch_failure_needs_fresh_evidence`, and gap 2 leaves the verify-collisions known-gaps list.

Tickets: docket-p9m.19.11

## Evidence

- **Before:** the formal check found a 13-step overlap. `launch-failed` for docket-2 cleared its claim, then a reader holding Git evidence from before docket-2's edits granted docket-1 the same file. The new CLI test failed on the same base.
- **After:** all 60 slots CLI tests pass, including an untracked edit, a committed edit and an untouched worktree. The stale-reader search covers 114,549 states without an overlap.
- **Seeded checks:** three planted mutations were each caught, then restored.
- `verify-collisions.sh` and the full gate passed at `defc1f74`. There is nothing to try by hand: the case needs a launcher failing late, which the tests reproduce.

## Merge Danger

**Door:** two-way

**Blast Radius:** slots

Every project's `launch-failed` path changes. A worktree that already had unreconciled edits before a launch attempt now keeps its claim until it is cleaned up or its build reports.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
