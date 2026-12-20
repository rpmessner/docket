## Summary

Tickets: docket-p9m.17
Design: None: nothing a user sees changes.

When an epic branch's work is done, its closing pull request into main can be approved and merged like any other, instead of reading `wrong_target`.

```diff
 merge verdict, target rule (unlinked project, work_branch = B configured)
   head B    -> base main    wrong_target
+  head B    -> base main    normal path: owner Approve or a clean carry, blockers still apply
   head C    -> base main    wrong_target   (unchanged, including prefix look-alikes of B)
   release branches          unchanged (release precedence from p9m.11 kept)
   linked projects, records-only merges   unchanged
```

## Evidence

- **Before:** `approved_epic_closing_pull_targets_the_default_branch` failed: `left: "wrong_target"`, `right: "owner_approved"`.
  **After:** it passes. The full CLI `receipt` suite passes 28/28, including other heads and a prefix look-alike into main (still `wrong_target`) and a declared staging release (still `release_branch`).
- Carry: `a_clean_tip_merge_carries_the_epic_closing_approval` passes. A clean merge of the default tip into an approved closing pull request reads `Carried`.
- Gates exit 0 at 258c92b3 on base 9d4c274f: `scripts/gate.sh`, the verify-merge unit tests, and the full `verify-merge.py` run against the local hooks and the Pi guard.
- Not changed, noted for later: with a distinct configured work branch, `B -> staging` still reads `wrong_target`, as p9m.11 left it.

## Merge Danger

**Door:** two-way

**Blast Radius:** merge verdict

Only the exact pair (head = configured work branch, base = default branch) is newly admitted; approval, carry, pin and blocker rules all still apply to it.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
