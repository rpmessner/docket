## Summary

Tickets: docket-nu9
Design: None: nothing a user sees changes.

Merge rules now apply to any project whose work branch isn't its default branch. Before, they applied only to linked projects.

```text
Rules for a checkout
  Open                        work branch is the default branch: today's behaviour
  WorkBranch{branch, linked}  only recorded pull requests into `branch` approve
                              rules 2-4 (target, recording, stacked) for any such project
                              rule 5 (freshness) stays linked-only
  Unresolved(reason)          every approval refused, reason names the fix
```

- The work branch comes from `docket.toml` or a `docket work-branch` registration, through `Repository::branches`.
- The window's pull request cards use the existing linked states for these projects: Other target branches, Managed on GitHub, Waiting on parent, the `→ base` label, and Record in Docket.
- Record in Docket commits only while the main checkout is on the work branch.
- New or changed copy. It uses the existing error line, and no layout changes:
  - Approve with an unresolved work branch: `Work branch unknown: run docket branch.` The full reason, with the `git remote set-head origin -a` fix, is in `docket pull show` and `docket branch`.
  - Record on the wrong branch: `Not recorded. alpha: On "main", not work branch "develop".`
  - The WrongTarget text says "work branch" instead of "linked work branch".

## Evidence

- CLI tests (`receipt.rs`):
  - A work-branch project approves only recorded pull requests into its work branch. Into main, it refuses with `wrong_target`. Unrecorded or missing-ticket pull requests are refused.
  - An unresolved work branch refuses with `work_branch_unresolved`, naming the fix.
- Window tests (`input_tests/work_branch.rs`) use the real listing read with a stubbed `gh`:
  - other target branches, then retarget and approve;
  - Record refused on main, with nothing written;
  - Record on develop commits, and main is untouched;
  - unresolved, so Approve is refused.
  - Offscreen captures at 1158×689 with made-up data are in `builds/docket-nu9/evidence/`. Each new line fits on one line.
- Core model: `linked-model 10080 386`, including the work-branch, registered and unresolved kinds. There is a test that a record lands only on the work branch.
- verify-merge, exit 0: 51 receipt cases, 0 mismatches. Python, shell and Pi all switched. 0 discrepancies.
- Deliberate weakenings were each caught by `linked_merge` and the matching receipt case:
  - accepting any base;
  - treating unrecorded pull requests as recorded;
  - treating a branches error as Open.
- The full gate is recorded with closeout.
- **Not verified:**
  - a live installed window;
  - the paired far-approve path, which has no production caller for these rules.

## Merge Danger

**Door:** two-way

**Blast Radius:** approvals

Fails closed. An unlinked repo with an origin but no cached `origin/HEAD` is now refused, with `work_branch_unresolved` and the set-head fix in the message. Every configured repo with an origin has `origin/HEAD`.

`docket pull show --json` gains one reason value; every guard treats any reason other than `owner_approved` as a refusal.

Follow-ups filed:
- docket-40o: read records from the work branch, not the main checkout's HEAD.
- docket-0hl: advance verify-merge's Sync line.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
