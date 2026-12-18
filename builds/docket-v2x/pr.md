## Summary

Tickets: docket-v2x

Design: docket-v2x docket-q-159bdbde1e192779 4d0abdc7da7adfcec1a23d616f2a62488727107839fd460cbd867c46270e7326 Grouped

In a project whose tickets live apart from its code repo, only pull requests into the linked work branch can be approved in docket. Others are grouped below and left to the owner.

```diff
 Pull requests tab (linked project, work branch develop)
   1 waiting                      # off-target pulls no longer counted, nor in the tab badge
   #12 feat/photo-kit-album → develop    [Send back] [Approve on Local]
+  ─ Other target branches · 1 ─
+  #11 release/2.4-presets → main        muted stripe and pill, no buttons
+      "You merge and deploy this one yourself."

 docket pull show / merge guard
-  approved_at(head)
+  approved_at_target(head, baseRefName)   # wrong target → "target branch does not match the linked work branch"
   unlinked repos: any target, unchanged
```

Linked cards show `head → base`, and the base never truncates at narrow widths.

Visual change: docket-v2x/dark-658: grouped off-target pull at 658 dark
Visual change: docket-v2x/light-658: grouped off-target pull at 658 light
Visual change: docket-v2x/dark-1198: grouped off-target pull at 1198 dark
Visual change: docket-v2x/light-1198: grouped off-target pull at 1198 light

## Evidence

Captured: f6b8c4e641655e3f460219efac7112562e2883a9 1ae39d6a13f420676dc1f3317d1cb34660e380f4

Made-up linked project `alpha` (code repo `./darkroom`, work branch `develop`) with #11 into `main` and #12 into `develop`. The coordinator re-ran `capture_target_branch` at the head above; the pictures match the build's byte for byte.

- **Before:** both pulls showed Approve on Local and counted as 2 waiting; the target branch was hidden.
- **After:** window tests cover grouping, counts, missing buttons and the unlinked case; `tests/receipt.rs` and the `verify-merge` corpus add linked on-target (approved) and off-target (`wrong_target`) cases. `scripts/gate.sh` passed at this head.
- **Not verified:** the Mac run, and a real linked repo on work_mac; both wait for the work_mac docket session.

## Merge Danger

**Door:** two-way

**Blast Radius:** approvals

Only tightens approval: a linked project's off-target pull can no longer pass the merge guard. Unlinked projects are unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
