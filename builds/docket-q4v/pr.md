## Summary

Tickets: docket-q4v
Design: None: nothing a user sees changes.

The five merge rules for a repo linked to a separate code repo are now all enforced by `docket pull show`, and an executable model checks them. Rule 5 is the owner's pick B-split (docket-q-863bddd9aa373edf): approval in a linked repo holds only while GitHub checks pass at the head and the pull request contains the latest work branch tip. Unlinked repos, docket included, behave as before.

```text
docket pull show URL --json          (same 6-key v1 answer; hooks unchanged)
  unlinked repo -> as before
  linked repo
    1 exact head approved            (unchanged)
    2 target is the work branch      (unchanged)
    3 pull request is recorded       (unchanged)
    4 stacked waits for its parent   (unchanged)
  + 5a statusCheckRollup non-empty, every check passed   else checks_missing / pending / failed
  + 5b compare work_branch...head: head contains its tip  else base_behind
```

- The GitHub compare call lives in `forge` with the other host details.
- `crates/docket-core/tests/linked_merge.rs`: a lifecycle machine (7 states × 15 events) and an exhaustive run of the real store over 4,032 combinations (338 approve).
- `verify-merge`: 41 receipt cases (was 18), linked transitions (racing push, retarget, checks turning red, work branch advancing) and the skill doc updated with all five rules.

## Evidence

- Red then green at each seam: the check and freshness evaluators, the compare endpoint, and `docket pull show` for a linked repo (17 CLI receipt tests).
- Each rule weakened on purpose, one at a time, and `verify-merge.py` failed for it (rules 1 to 5b, plus prefix-matching evidence 42 vs 420); each edit reverted.
- `verify-merge.py` at 254a4171: exit 0; linked model 4,032 states, 0 mismatches; 441 file sets and 137 command checks, 0 discrepancies; Python, shell and Pi guards all switch.
- A live compare against this repo: `identical` at 41af53d4, `behind` by 20 at an older head.
- Full gate recorded with closeout at the head.

Not verified: a linked repo on macOS. Nothing here is platform-specific (no paths or processes), and there is no linked repo on the desktop to try it against.

## Merge Danger

**Door:** two-way

**Blast Radius:** merges

Only linked repos change, and only toward refusing. If a linked repo's checks never report, its merges are refused until they do. GitHub's `--match-head-commit` is the only atomic part: a check or work branch change between `pull show` and the merge isn't caught (written in the skill doc).

🤖 Generated with [Claude Code](https://claude.com/claude-code)
