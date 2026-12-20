## Summary

Tickets: docket-p9m.13
Design: docket-p9m.13 docket-q-3807f1e22b0dc785 7b4c5ce0b3418afb44b886df2d12bc7bed3f706a6246d8f290e1763f9d06bd48 Under the receipt as built
Visual change: docket-p9m.13/carry-1198-dark: a carried approval reads Approved, with the carried-from line under the Approved on Local receipt and no Approve offered again (wide, dark).
Visual change: docket-p9m.13/carry-658-light: the same carried row at 658, light.
Visual change: docket-p9m.13/blocker-release-1198-dark: an open blocker shows in red under the status and leaves Approve available; a declared release pull sits under Other target branches as Managed on GitHub, with no Approve or Send back (wide, dark).
Visual change: docket-p9m.13/blocker-release-658-light: the same blocker and release rows at 658, light.

```text
pull request row (window)
  carried approval (merge_verdict = approval_carried)
    status Approved, receipt, then "Approval carried from 3b74f24"; no waiting item
  open blocker       → red line under status; Approve stays enabled
  release target     → Other target branches, "Managed on GitHub", no actions
row facts: Store::row_explanation(PullHead), read-only, from the existing blocker and target readers
  (docket-p9m.20 extends it with typed requirements; `docket pull show --json` unchanged)
```

The merge verdict, CLI JSON and guards are unchanged; row facts never grant approval.

**Differs from the pictures:** the carry line sits 4 px further in, following the base branch's new action inset. The Needs you tab and the action alignment come from the integration base.

## Evidence

Made-up data (a fictional Harbor repository, a real two-parent tip merge and receipt, a local `gh` fixture), native window in headless Sway.

Captured: 40833877aa09603d4933ec455ff2bb578aa23583 9e1017036ce452d20de9dfcdfa3e488420803371

- **Before:** the three rendered tests failed: a carried receipt didn't show Approved, the blocker wasn't named, and the release target wasn't under Other target branches. The core test found no blockers on the unapproved pull and no release fact on the `wrong_target` one.
- **After:** all three pass, as do 33 pull-button tests and 12 merge-order tests. Closing the blocker clears the fact without approving; the release fact doesn't alter `wrong_target`. `pull show --json` gives the same verdicts before and after: `approval_carried` for #17, `missing` for #15 and `wrong_target` for #12.
- The red text has 6.35:1 contrast dark and 5.77:1 light.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at 9e101703 on base 40833877. Merging #465 moved the release-target refusal into the shared owner-actions operation, and Release joined the shared pull state machine, so the window keeps one machine and an approval still refuses a target that became release-managed (red then green in owner_ops tests).
- **Not verified:** the cross-tool guard comparison and real GitHub.

## Merge Danger

**Door:** two-way

**Blast Radius:** pull-requests-screen

Display and a read-only row-facts reader; nothing that decides a merge changes.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
