## Summary

Tickets: docket-3rl

Design: None: nothing a user sees changes.

A pull request no longer shows "Pending · Waiting for checks" when every check has finished. On 2026-12-16 GitHub reported one job as in progress while also giving it the result success and a completion time; docket read the result only when the status said completed, so the row stayed Pending and Refresh could not clear it.

```diff
 a check's result
-  status is COMPLETED  → its conclusion
-  otherwise            → its commit-status state (none for a running job → pending)
+  has a conclusion     → that conclusion, whatever the status says
+  otherwise            → its commit-status state (none for a running job → pending)
```

The window had its own copy of this rule; it now uses the one in the core, which the far-machine cards already used. No change to how rows look or to the approval, Send back or advisory rules.

## Try it

After this is installed, open Decisions → Pull requests in the dotfiles project. If GitHub still reports that job as in progress, pull request 99 shows as ready for review, not Pending. If GitHub has corrected itself, there is nothing to see.

## Evidence

- Two new tests failed on the base with GitHub's exact shape (one check in progress with result success beside ten completed): the window said Pending and the core returned no result. Both pass now.
- Also covered: in progress with result failure shows Failing; neutral and skipped as before; running or queued with no result (null or empty) still Pending; a commit status with only a state unchanged.
- The advisory check tests pass unchanged.
- `scripts/gate.sh` exited 0: 974 tests passed.

**Not verified:** against live GitHub or in your real window; the tests use made-up rows in the shape GitHub returned.

## Merge Danger

**Door:** two-way

**Blast Radius:** checks

A check that carries a failing result while still marked in progress now shows as failing at once, where before it showed as pending until the status caught up.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
