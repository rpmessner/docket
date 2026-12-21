## Summary

docket reports two facts the guards outside it currently work out or hard-code. Part of your request to "critique our integrations with our various python scripts and see if things can be brought inside the app".

```diff
+ docket pull checkout URL --json   the local checkout a pull request belongs to
+                                   (null with a reason: watch-only, no match, ambiguous)
+ docket guard paths --json         docket's record folders, owner-only commands and flags,
+                                   and owner actions in the window
  docket pull show URL --json       unchanged: exactly its five keys, now pinned by a test
- record folder names written as text in many places in docket-core
+ one declaration (store_paths.rs) that the code and the new command both read
```

The ticket first said to add the checkout to `pull show`. The merge guard requires exactly five keys from it, so a sixth would have made the guard refuse every merge until a hook in another repository changed. It is a separate command instead. Neither new command writes a record, contacts GitHub or approves anything. The hooks are not changed here.

## Try it

After this is installed, from the docket checkout: `docket guard paths --json` lists the folders and commands; `docket pull checkout https://github.com/rpmessner/docket/pull/223 --json` prints this checkout's path.

## Evidence

- **Before:** the merge guard runs `git remote get-url` for every configured repository to find a checkout; three guards carry their own copies of the folder names.
  **After:** one call each. A test fails if a record folder or an owner-only command exists that the list omits.
- Checkout lookup tests: two origins with the same repository name, a fork, an ambiguous match, watch-only, no match, a non-canonical URL.
- The merge approval check suite (`verify-merge`) against this branch: 12 approval cases with 0 mismatches; 441 record sets and 137 commands with 0 discrepancies between docket and the three guards.
- `scripts/gate.sh` exited 0.

**Not verified:** the guards do not use the new commands yet, so no process starts are saved until the dotfiles side switches.

## Merge Danger

**Door:** two-way

**Blast Radius:** medium

Folder names for approvals, holds, questions and steps now come from one declaration: a wrong name there would make docket look in the wrong place. The names are pinned by a test and the approval suite passed. `pull show` and what the guards allow are unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
