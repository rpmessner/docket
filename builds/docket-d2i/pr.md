## Summary

Spec decision 42 said the owner chose the clone's Git folder for questions and steps. The question he answered (docket-q-8180f93acef67b81) only asked whether decisions live outside the tracked tree; the folder was the coordinator's choice.

```diff
 42. (owner, 2026-12-14, docket-q-8180f93acef67b81) Keep decisions outside the tracked tree.
-    Use `<git common dir>/docket/` alongside Go and holds rather than the user data folder:
-    Git already identifies the clone across worktrees, without a checkout path mapping.
+    The coordinator chose `<git common dir>/docket/` alongside Go and holds rather than
+    the user data folder. Git already identifies the clone across worktrees without a
+    checkout path mapping.
```

Also carries ticket records closed today: docket-dnc.44 (handover done), docket-adw (old in-tree records removed from the main checkout), docket-u0k (decision: the coordinator publishes window ticket edits), and the new tickets filed from them.

## Evidence

- **Before:** decision 42 credited the owner for the folder choice.
  **After:** one hunk in `docs/specs/docket.md`, decision 42 only; `scripts/guard-text.sh` ok; `docket check` valid.
- Nothing to try: text and ticket records only.

## Merge Danger

**Door:** two-way

**Blast Radius:** none

Documentation and ticket files only.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
