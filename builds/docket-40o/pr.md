## Summary

Tickets: docket-40o
Design: None: nothing a user sees changes.

For an unlinked project whose work branch isn't its default, recorded pull requests are now read from the work branch, so a record stays visible whatever branch the main checkout is on.

```diff
 Recorded::load -> record_revision
   linked project, or work branch = default    -> HEAD (unchanged)
-  other unlinked work branch                   -> HEAD
+  other unlinked work branch                   -> refs/heads/<work branch>
+                                                  missing ref: no committed records; build branches still match; no HEAD fallback
   unresolved                                   -> refuse (WorkBranchUnresolved)
 record_pull: unchanged, commits only while the main checkout is on the work branch
```

When an unlinked work-branch project's pull request is refused as `unrecorded`, `docket pull show` text adds `Recorded pulls are read from work branch "<branch>".`

## Evidence

- **The bug:** `record_on_work_branch_stays_visible_when_main_checkout_moves_off_it`.
- **Missing ref:** `missing_work_branch_ref_refuses_recorded_url_and_keeps_build_branches`. A recorded-only URL is refused and the text names `develop`; a build branch still approves.
- **Core:** `work_branch_records_are_read_from_the_work_branch_not_the_checkout`. The 10,080-state sweep is unchanged, with 386 approving.
- **verify-merge:** a new receipt case, `work-record-elsewhere`. Exit 0: 52 receipt cases, 0 mismatches. Python, shell and Pi all switched, with 0 discrepancies.
- **Deliberate weakening** (read `HEAD` again): fails the receipt test and `work-record-elsewhere` (`expected owner_approved ... got unrecorded`). It was reverted.
- **Gate:** the full gate is recorded with closeout.

## Merge Danger

**Door:** two-way

**Blast Radius:** approvals

Only unlinked projects with a separate work branch change. Linked projects, and projects whose work branch is the default, read as before.

Reads of the work-branch ref aren't locked against a concurrent `update-ref`: a read sees either the old commit or the new one. `Recorded::load` now resolves the rules first, which costs a few `git` calls.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
