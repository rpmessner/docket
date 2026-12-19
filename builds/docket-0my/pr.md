## Summary

Tickets: docket-0my
Design: None: nothing a user sees changes.

This is the docket side of an opt-in records-only merge. A pull request that changes only `tickets/` and `builds/` files (your answer docket-q-1accdba2dd1b728a) into a project's work branch can be allowed without the owner's Approve once its required checks pass. It applies only where the project committed `records_merge = true` on its default branch. **The guards are ready:** dotfiles dot-27u (513bec4) accepts `records_only`, and Pi's house-guard delegates to that hook. Nothing loosens until a project commits `records_merge = true` on its default branch.

```text
docket pull show URL
  owner path first (unchanged)
  only missing / stale / unrecorded give way; not_owner, malformed... keep refusing
  records rule (records_merge = true, read only from cached origin/<default>:docket.toml):
    target == resolved work branch                  else owner refusal stands
    full file list read (paged; count must match)   else unavailable, exit 1
    every path (both rename sides) under tickets/ or builds/   else owner refusal stands
    required checks (all but advisory_checks from the same blob)
      pass -> reason records_only, approved true, approved_at null
      else -> checks_failed / checks_pending / checks_missing
```

- Linked projects ignore the setting, because their pull requests live in the code repo. So do projects whose work branch is the default branch.
- A setting that's on only in the working tree changes nothing.
- Other projects send the same `gh` field list as before.

## Evidence

- **Exhaustive model:** `records_merge.rs` runs the real `Store::merge_verdict` over 9,072 combinations of setting × recording × target × receipt × file list × checks. 96 come out `records_only` and 594 `owner_approved`, with 0 mismatches. A `builds/` change, alone or mixed with `tickets/`, qualifies; one other file disqualifies it. The working-tree controls hold.
- **CLI tests with a fake `gh`:**
  - 250 files over 3 pages with an advisory failure is allowed.
  - Each of these refuses: another path, a rename out of code, another branch, failed or pending checks, only advisory checks or no checks, a missing or short page, and 3001 files.
- **Live probe:** the real files endpoint on PR 381 (1020 files) returned 11 pages with exactly `filename` and `previous_filename`.
- **verify-merge:** exit 0 against the installed guards, with `records model: 9072 states, 0 mismatches` and 68 receipt cases. Python, shell and Pi report `records merge: enabled` and allow exactly the allowed cases, refusing `records-builds-plus-other`.
- **Seven deliberate weakenings,** each caught by the model or unit tests and by a receipt case:
  - setting read from any blob;
  - the target check dropped;
  - `any` paths instead of `all`;
  - renames' `previous_filename` ignored;
  - failed checks treated as passing;
  - a break on a failed page;
  - `not_owner` giving way.

  All were reverted, and SKILL.md lists them.
- **Gate:** the full gate is recorded with closeout.

## Merge Danger

**Door:** two-way

**Blast Radius:** merge approval

This adds a second allowed reason, `records_only`, to `docket pull show`, and the installed guards already accept it. Nothing changes until a project commits `records_merge = true` on its default branch. After that, the house rule "merge only after the owner's Approve" no longer applies to that project's pull requests changing only `tickets/` and `builds/`.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
