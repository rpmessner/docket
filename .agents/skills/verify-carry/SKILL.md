---
name: verify-carry
description: Use when changing carried pull request approval (`approval_carried`), the first-parent carry walk, Git's clean tip merge check, or the visual-overlap refusal.
---

# Verify carried approval

A head reads `approval_carried` only if every commit after the nearest owner-approved head on its first-parent chain is a clean tip merge: exactly two parents, the second on the first-parent lines of both the cached base and GitHub's exact base tip, and a tree equal to Git's conflict-free default merge of those parents. Otherwise the old approval could cover edits the owner never saw. The walk is limited to 64 commits and refuses visual overlap. An unreadable live ref or pinned history returns `unavailable`. See [merge-strategy decisions 9 and 12](../../../docs/specs/merge-strategy.md#decisions).

## Run

From the repository root, with mise Rust, the locked dependencies cached, GNU `timeout`, and Git on `PATH`:

```sh
timeout 600 bash .agents/skills/verify-carry/verify-carry.sh
```

On Linux the runner requires Bubblewrap so a missing sandbox cannot count as a system-attributes pass. Other platforms run the remaining checks and report that coverage gap. Tested with Rust 1.100.1 and Git 2.56.1. The test binaries also run in `scripts/gate.sh`; the skill runner is the focused offline check. It enumerates inputs at the `Graph` boundary and calls the real Rust `carry` rather than translating the walk into a separate model checker. A prefix predicate supplies the expected result.

## Read the result

- **`carry_model`**: All combinations of ten link classes and receipt present/absent on each first parent for 0–3 steps (8,421 spines). Classes cover clean, edited, conflict, off-base, unreadable base/merge/commit, and zero/one/three parents. Tree names distinguish equality at each step, and merge answers are keyed by the ordered parent pair. Longer spines check every receipt distance from 1 through 65 and every single failing link class at every position, plus a fully unapproved spine. The limit in the oracle is 64 independently of the product constant. The visual sweep checks all pairs of subsets of two paths (plus unreadable results), visual on/off, and each short nearest approved endpoint, with older approvals also present. It checks net changed paths from that endpoint to the live head, not transient edits in an individual merge. Successful walks must also report every second parent in the approved prefix.
- **`carry`**: Scratch Git repos and `Store::merge_verdict` cover a side commit reachable from base but not on its first-parent line, an extra edit, a hand-resolved conflict, a clean chain, missing objects/ref and visual overlap. They check that a merge driver or attributes cannot turn the model's `Conflict` into `Clean`. The system-attributes regression `a_system_attribute_does_not_make_a_default_conflict_carry` runs Git in a private `/etc` (docket-p9m.18): ordinary Git reports a clean merge, but carry must report `Stale` and `NoCarry::Conflict`.
- **`receipt`**: The CLI test `a_clean_tip_merge_carries_the_approval_and_names_the_approved_head` checks `approval_carried` and its earlier head. Fake `gh` cases also cover cached-only parents (`stale`) and unreadable pins (`unavailable`).
- **Failure**: Read `H0 first-parent steps` from newest to oldest. At step `i`, `Hi` has first parent `H(i+1)` when present; `first_parent_approved` describes that parent. A trace with `Edited` at step 0, `first_parent_approved: true`, and a `Carry` for `H1` means the walker carried an approval through a merge with extra edits. Check the synthetic `Graph` answers against the scope below. If the trace is valid, stop and report it in Git terms; a compile error, unavailable tool or missing fixture is blocked, not a pass.

A pass is exhaustive only within the stated projection. Real Git is covered by fixtures, not verified: assume a stable, acyclic commit graph, correct Git observations and an already validated receipt set. This does not exhaust longer spines with multiple faults, arbitrary Git histories and file contents, receipt authentication, ref/receipt changes during the lookup, or the interval before an actual merge.

## Review and maintain

Sync: `9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc`. Diff these paths from sync before interpreting a pass:

| Path | Correspondence to check |
| --- | --- |
| `crates/docket-core/src/pull/carry.rs` | `carry`, `MAX_CHAIN`, `clean_tip_merge`: first-parent walk, nearest approved endpoint, each link check, net overlap refusal. |
| `crates/docket-core/src/pull/carry/git.rs` | `carry_git`, `GitGraph::{open, commit, on_base_line, on_live_base_line, merge, changed, own}`: both base lines, ordered parents, default merge isolated from repository, user and system settings, and diff endpoints. |
| `crates/docket-core/src/pull/receipt/store.rs` | `carried`, `receipts_with_lock`, `visual`, `merge_verdict`: exact approval first, validated receipt and visual predicate, live corroboration before `Allowed::Carried`. |
| `crates/docket-cli/src/pull.rs` | `lookup` / `show`: only the carried verdict maps to `approval_carried`. |

### Seeded-bug check

In a disposable scratch edit, remove the tree-mismatch arm (`Merged::Clean { tree } if tree != commit.tree`) from `clean_tip_merge`. Run the same command. Expect exit 101 and `all_short_spines_and_owner_approval_placements` to report an `Edited` step at `H0`, approved parent `H1`, and an actual `Carry` for `H1` instead of no carry. A compile or sandbox error does not count. Restore the arm, verify there is no product diff, and rerun until the command exits 0.

Adjust the model only for intended changes and move the sync SHA only after confirming correspondence. Use `/maintain-formal-verification-skill` after unchecked changes to the covered paths.
