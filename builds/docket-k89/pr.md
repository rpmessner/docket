## Summary

Tickets: docket-k89
Design: None: nothing a user sees changes.

This adopts docket's repo factory file from the skills draft (skills PR 209, sk-xr6.5), corrected. It also makes `docs/coordinator.md` say builds launch through dispatch's `launch.py`.

```diff
+.factory/imports/house.yaml
+  prepare:   branch from the integration branch; PR into it, never main
+  build:     gate is scripts/gate.sh; scratch windows on workspace 15, closed before the report
+  review:    Mac check = a passing work_mac result for the exact head (scripts/mac/check.sh --full,
+             per step under a request ID); never the hosted macos.yml; builds never open a window on macOS
+  review:    protected files need the owner's approval
+  integrate: merge into the integration branch, install, relaunch the owner's window;
+             the owner merges the integration pull request into main
 docs/coordinator.md  Launching a build
-  git worktree add + hc run
+  launch.py prepare / fill / start (or go); never git worktree add or a bare hc run
```

## Evidence

- **Before:** `repo_factory.py --require` gave `missing repo factory file`, exit 1.
- **After:** it prints `Repo: rpmessner/docket`, lists the five differences and exits 0. Every stage name exists in the shared factory.
- **Gate:** the full gate and the factory check are recorded with closeout.

## Merge Danger

**Door:** two-way. Deleting the file restores today's behaviour.

**Blast Radius:** launches

Once the file is on the integration branch, `launch.py` refuses to launch while it is invalid. It validates now, but a later edit that breaks it would block docket launches until fixed.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
