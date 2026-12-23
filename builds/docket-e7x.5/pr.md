## Summary

Tickets: docket-e7x.5
Design: None: the window shows local pictures exactly as it already does for a linked project.

An unlinked project can keep its design pictures on the machine. Set `local_design_pictures = true` at the top level of the project's committed `docket.toml`. Its design questions and design-marked pull requests then take checkout-relative PNG paths (`builds/<ticket>/evidence/…`), and nothing is pushed to its remote.

```diff
 evidence::Source::for_repo(root)        # the one place that decides
-  Local  if the project is linked (code_repo)
+  Local  if the project is linked (code_repo)  or  committed docket.toml has local_design_pictures = true
   PrAssets otherwise
 design question store
+  a saved pr-assets question in an opted-in project -> names the first conflicting question and when the setting can be turned on
 window
+  opted-in project: questions and design-marked PRs use the local renderer; unmarked PRs still show GitHub images
```

The setting is read from the committed file, so it works from a worktree too. There's no migration of existing questions. It's documented in the README, `docket question new --help` and `docket --skill`. No guard or contract field changes.

## Evidence

- **Before:**
  - A local picture in a project with no remote failed with `design requires one GitHub origin`.
  - The CLI accepted a `pr-assets` URL despite the opt-in.
  - The window didn't load an opted-in question's local picture, and an ordinary pull request lost its GitHub image.
- **After:** all pass.
  - Core `local_evidence` and `forge_boundary`: 5 tests.
  - CLI `questions` and `contract`: 56 tests. They cover the local pick, the worktree read, the old-record diagnostic, a remote URL refused, a checkout escape and a non-PNG path.
  - Window `opted_in_`: 3 tests.
  - verify-merge passes, and so does the workspace gate at the head.
- **Not verified:** a real window, a real GitHub pull request, or a Mac install.

## Merge Danger

**Door:** two-way

**Blast Radius:** design-evidence

Off by default. Projects that don't set it, and linked projects, behave as before.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
