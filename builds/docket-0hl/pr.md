## Summary

Tickets: docket-0hl
Design: None: nothing a user sees changes.

This advances verify-merge's Sync line, after reviewing every change since the last sync.

```diff
 .agents/skills/verify-merge/SKILL.md
-Sync: docket 0ffa5fe; hooks a89237c; guard 4f8724c
+Sync: docket eef7354c; hooks 5d951ed; guard 154e6c9
 Review step 1 also lists:
+  pull/rules.rs (Rules::resolve, allows_target)
+  docket-owner.py (both wrappers run it before the merge check)
+  the guard's checkDestination / check-file.py
```

There are no changes to the projection, corpus or expected edges. None of the changes in between was meant to change a merge verdict, and none did.

## Evidence

- **Correspondence was checked for every change in between:**
  - Hooks:
    - `merge-approval.py` and `block-dangerous-shell.sh` are unchanged.
    - `docket-owner.py` changes are equal or stricter: a larger built-in list, the new records-path inventory shape, `docket/work-branch`, and longer timeouts that still refuse on failure.
  - Guard:
    - `index.ts` is unchanged.
    - `check-file.py` refuses writes to the records store and moving or removing store folders.
  - Docket:
    - nu9's rules were already maintained and weakening-tested in #389.
    - Other changes don't touch a merge verdict: lock timing, display-only forge calls, notice delivery, a picture limit, and read-only holds.
- **Clean run:** exit 0.
  - `linked model: 10080 states (386 approve), 0 mismatches`
  - `docket: 51 receipt cases, 0 mismatches`
  - Python, shell and Pi all switched.
  - `441 file sets, 137 command checks; 0 discrepancies`
- **Previous-CLI run:** the question JSON is identical.
- **Prefix weakening** (`accepted_pull` uses `starts_with`): `approval_head_table` and `merge_approval_closure` fail on `/pull/420` against `/pull/42`, and verify-merge exits 1. The edit was reverted.
- **Gate:** the full gate is recorded with closeout.

## Merge Danger

**Door:** two-way

**Blast Radius:** docs

This is documentation only. The skills coordinator has a possible house-guard gap the review found (`mv -t DEST DIR` source handling in `check-file.py`). It is outside this repo.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
