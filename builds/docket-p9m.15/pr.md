## Summary

Tickets: docket-p9m.15
Design: none; nothing a user sees changes.

An approval carries across base merges only if every merged-in base commit is on GitHub's actual base branch, not just the local copy of it.

```diff
 docket pull show URL  (approval at an older head, clean merges since)
   local checks: cached base, merge-tree, visual   (unchanged)
+  one gh read of the pull's exact base ref on GitHub
+  every carried second parent must be on that commit's first-parent line
+    any outside it            -> stale
+    GitHub unreadable/odd pin -> no carry (fails closed)
   -> approval_carried
```

Exact-head approval, the records-only rule and the verdict JSON shape are unchanged.

## Evidence

- **Before:** `a_clean_tip_merge_of_a_cached_only_base_commit_is_stale` returned `approved_head`: a base commit that existed only locally still carried.
  **After:** it returns the stale refusal. All 28 receipt tests pass. The fake `gh` shows one base read per chain and none for exact-head approvals, and rejects failed, malformed or mismatched pins.
- Mutation: changing `all` to `any` in the first-parent check makes `a_carry_chain_requires_every_second_parent_on_github` fail. Restoring it clears the failure.
- verify-merge: 4 unit tests, and the full run against the Claude hooks and Pi guard (5 carry and 71 receipt cases), with no mismatches.
- **Conflict round:** merged the work branch at 9d4c274f, which conflicted with p9m.18 (#427) in the receipt store, the pull CLI and the verify-merge skill. Both sides hold: p9m.18's release-target preflight and Git environment isolation, plus this PR's single GitHub base-ref read for a locally clean carry. No tests were dropped: carry 14 passed, receipt 30 passed, verify-merge unit tests 4 passed, and the full verify-merge run exited 0 (76 receipt cases, 5 carry cases, both state models with zero violations).
- **Second conflict round:** merged the work branch at dc42cf17, which conflicted with bzn (#423, typed merge verdict) in the receipt store and the pull CLI. Precedence is preserved: release preflight, exact owner approval, corroborated owner carry, typed approval, then records only. An unreadable GitHub pin can't fall through to a typed or records approval. The carry model now checks every second parent. verify-carry passed (15 Git fixtures, 3 model tests, 41 CLI receipt tests), and the full verify-merge run exited 0 with zero mismatches (79 receipt cases, 5 carry cases).
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at 15993833 on base dc42cf17.

## Merge Danger

**Door:** two-way

No records or formats change. Reverting restores carries judged on the local copy alone.

**Blast Radius:** approvals

Carries can only get stricter. When GitHub can't be read, a would-be carry fails closed and needs a fresh Approve.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
