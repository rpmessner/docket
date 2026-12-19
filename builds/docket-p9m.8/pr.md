## Summary

Tickets: docket-p9m.8
Design: None: nothing a user sees changes.

When a sibling merge moves the base, a pull request you approved keeps your approval if the only change since is a clean merge of the new tip. `docket pull show` answers `approval_carried` and names the head you approved.

```text
merge_verdict(pull at head H)
  exact owner Approve at H                → owner_approved            (unchanged)
  else walk first parents back from H (≤ 64) to the nearest approved head A
    every commit passed is a clean tip merge:
      exactly two parents
      second parent on the base's first-parent line (cached origin ref, no fetch)
      tree == git's default merge, with no conflict, run in a scratch repo
              (no local config, attributes, drivers, replacements or grafts)
    visual ticket and the merge touched the PR's own paths → stale (pictures)
                                          → approval_carried, approved_head A, approved_at A's time
  else records only, missing, stale       (unchanged)
```

```diff
 docket pull show --json
+  reason: "approval_carried"
+  approved_head: "<40-hex A>"      # only with approval_carried; version stays 1
```

Every other answer keeps its exact six keys. `check_pull`, `approved_at_pull` and the window stay exact-head only.

## Evidence

- **Verdict, 13 tests against the real `Store::merge_verdict` in temporary repositories:**
  - behind only: still `owner_approved` at A;
  - clean, no visual overlap: carried;
  - visual overlap: `stale`, while the same merge carries for a `Visual change: No` ticket;
  - hand-resolved conflict: `stale`;
  - a chain of two clean merges: carries.
- **No carry:** an extra edit, an extra commit, a rebase, a second parent off main, a committed `merge=union` attribute, a configured `keep` driver, a missing base ref and an unknown head all read `stale`.
- **Records only and linked projects:** carry runs before records only. A linked project carries, and Rule 5 still refuses a stale base.
- **CLI with fake `gh`:** the exact JSON with `approved_head`, and the text line naming both heads.
- **Deliberate weakenings fail tests:**
  - dropping the tree comparison;
  - skipping the off-base check;
  - running the merge in the real repo.
- **verify-merge:** 68 receipt cases plus 3 carry cases, 0 mismatches. The shell and Pi guards report carried approval `not enabled`.
- **Gate:** the full gate is recorded with closeout.

## Merge Danger

**Door:** two-way

**Blast Radius:** merge approval

- **Guards refuse it for now:** the dotfiles merge hook and skills close-out refuse the new reason, so a carried pull request still needs a fresh Approve until dot-i65 and sk-czw land.
- **Verdict order:** a stale head is now checked for a carry before records only.
- **Cached base ref:** the carry trusts the cached `origin/<base>`, as records merge trusts cached `docket.toml`. Checking the base commits against GitHub is filed as a follow-up under docket-p9m.
- **Review-clean evidence:** merge-types' review-clean evidence doesn't exist yet. It's noted on docket-bzn to carry the same way.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
