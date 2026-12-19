## Summary

A project can now name the branch its work lands on, in its tracked `docket.toml`, and agents read it with one command. Docket's own setting points at the split-desk integration branch. This is what the skills close-out scripts need to publish docket builds themselves; until they use it (sk-h7n) I keep opening docket pull requests by hand.

```diff
 docket.toml (tracked, changed only by pull request)
+  work_branch = "feat/docket-dnc.37.3-split-desk"

 docket CLI
+  docket branch --json
+    {"work_branch":"feat/docket-dnc.37.3-split-desk","default_branch":"main"}
+    no work_branch set          work_branch equals default_branch
+    branch not on the remote    exits 2, names docket.toml and the branch, prints no JSON
+    no remote, or no default    exits 2 with the reason
+    never fetches; reads the remote branches git already knows locally
```

Nothing in the window changes.

## Try it

After this is installed, in the docket checkout:

```console
$ docket branch --json
{"work_branch":"feat/docket-dnc.37.3-split-desk","default_branch":"main"}
```

In a project without the setting, both values are its default branch.

## Evidence

- **Before:** `docket branch` was an unknown command; the skills scripts assumed the default branch and refused to publish a docket build on 2026-12-15.
  **After:** five command tests pass against temporary repositories with a local bare remote: a non-main default read from a subdirectory, a configured branch with the remote offline, a branch that exists only locally or under a similar name (refused), a missing remote with leftover refs (refused), and a missing or dangling default even with a valid setting (refused).
- A wrong setting only affects this command: in a scratch repository with `work_branch = "retired"`, `docket branch --json` exited 2 while `docket ls --json` still worked.
- `scripts/gate.sh` exited 0 on this branch with the integration branch merged in.

**Not verified:** not run against the live GitHub remote, and the skills scripts do not read it yet. A branch deleted on GitHub still passes until the local copy of the remote's branches is pruned.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

A new command and one optional setting. When this integration branch is retired, `work_branch` in `docket.toml` must be changed or removed in the same batch, or the command will name a finished branch.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
