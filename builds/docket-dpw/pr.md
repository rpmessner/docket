## Summary

Tickets: docket-dpw

`docket branch --json` now reads the work-branch setting from GitHub's copy of the default branch (the locally cached `origin/main`), not from the checkout it runs in. This is your pick, "On main, read from GitHub's copy of main".

```diff
 docket branch --json
-  work_branch = work_branch in this checkout's docket.toml
+  work_branch = work_branch in docket.toml as it stands on origin/<default branch>
+                (cached ref, no network call)
   unset there                 -> the default branch
   names a branch origin lacks -> exit 2, error names origin/<default>:docket.toml
+  that copy is unreadable or not valid TOML -> exit 2, same form
```

The answer is the same in the main checkout and in every worktree, and a build cannot change where its own pull request goes by editing the file on its branch. Every other setting in `docket.toml` is still read from the checkout. The JSON shape and exit codes are unchanged, so the skills scripts need no change.

Until the setting is on `main`, the command answers `main` everywhere. I open that one-line pull request into `main` after this merges.

## Try it

After this is installed, in the docket checkout: `docket branch --json` prints `{"work_branch":"main","default_branch":"main"}`. After the one-line pull request into `main` merges and the checkout has fetched, it prints the integration branch as `work_branch`, in the main checkout and in any worktree.

## Evidence

- **Before:** a test with the setting only on the remote's default branch got the default branch back.
  **After:** it gets the named branch. Nine command tests pass against local bare remotes: setting only on the remote; edited or added only in the working tree or on a feature branch (ignored); a worktree and a detached checkout (same answer); no file or no key (unset); a corrupt or malformed file at the ref (refused); the named branch missing; no `origin`.
- `main` as it is today ignores the new key in `docket.toml` (its settings reader does not reject unknown keys), so adding the setting to `main` does not break older installs.
- `scripts/gate.sh` exited 0 at the code of this head (the last commit adds only the brief, report and ticket record).

No pictures: nothing a user sees in the window changes.

**Not verified:** the command after the setting is actually on `main` (that needs the one-line pull request merged and a fetch).

## Merge Danger

**Door:** two-way

**Blast Radius:** small

One command's answer. The answer is as fresh as the last fetch: after you merge a change to the setting, a checkout that has not fetched keeps the old answer.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
