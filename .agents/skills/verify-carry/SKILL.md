---
name: verify-carry
description: Use when changing carried pull request approval (`approval_carried`), the first-parent carry walk, Git's clean tip merge check, or the visual-overlap refusal.
---

# Verify carried approval

A head reads `approval_carried` only if every commit after the owner-approved head on its first-parent chain has exactly two parents, its second parent was on the base's first-parent line, and its tree equals Git's clean default merge of those parents. Otherwise the old approval could cover edits the owner never saw. See [merge-strategy decisions 9 and 12](../../../docs/specs/merge-strategy.md#decisions).

## Run

From the repository root, with the locked Rust dependencies already cached and Git on `PATH`:

```sh
timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test --offline --locked --no-fail-fast -p docket-core --test carry_model --test carry
```

This runs with Rust 1.100.1, Cargo.lock and Git 2.56.1 (versions used at sync). Both tests also run in `scripts/gate.sh`. The Rust test runner exhaustively enumerates a finite projection of the graph at the `Graph` boundary and calls real `carry`; a separate prefix predicate checks its result. There is no second implementation of the walk and no solver, service or network setup.

## Read the result

- **`carry_model`**: All combinations of ten link classes and receipt present/absent on each first parent for 0–3 steps (8,421 spines). Classes cover clean, edited, conflict, off-base, unreadable base/merge/commit, and zero/one/three parents. Tree names distinguish equality at each step, and merge answers are keyed by the ordered parent pair. Longer spines check every receipt distance from 1 through 65 and every single failing link class at every position, plus a fully unapproved spine. The limit in the oracle is 64 independently of the product constant. The visual sweep checks all pairs of subsets of two paths (plus unreadable results), visual on/off, and each short nearest approved endpoint, with older approvals also present. It checks net changed paths from that endpoint to the live head, not transient edits in an individual merge.
- **`carry`**: Real scratch Git repos and `Store::merge_verdict` check how that projection connects to Git and receipts. They cover a side commit reachable from base but not on its first-parent line, a conflict masked by local drivers or attributes, an extra edit, a hand-resolved conflict, a clean chain, missing objects/ref and visual overlap. The full gate also runs the CLI receipt test `a_clean_tip_merge_carries_the_approval_and_names_the_approved_head`, which checks the `approval_carried` JSON reason and approved head and distinguishes stale and exact-head approval.
- **Failure**: Read `H0 first-parent steps` from newest to oldest. At step `i`, `Hi` has first parent `H(i+1)` when present; `first_parent_approved` describes that parent. A trace with `Edited` at step 0, `first_parent_approved: true`, and `Ok("H1")` means the walker carried an approval through a merge with extra edits. Check the synthetic `Graph` answers against the scope below. If the trace is valid, stop and report it in Git terms; a compile error, unavailable tool or missing fixture is blocked, not a pass.

A pass is exhaustive only within the stated projection. Real Git is covered by fixtures, not verified: assume a stable, acyclic commit graph, correct Git observations and an already validated receipt set. This does not exhaust longer spines with multiple faults, arbitrary Git histories and file contents, receipt authentication, ref/receipt changes during the lookup, or the interval before an actual merge.

## Review and maintain

Sync: `793ad20291e89ba9098e58b966c2a83f140f1ef5`. Diff these paths from sync before interpreting a pass:

| Path | Correspondence to check |
| --- | --- |
| `crates/docket-core/src/pull/carry.rs` | `carry`, `MAX_CHAIN`, `clean_tip_merge`: first-parent walk, nearest approved endpoint, each link check, net overlap refusal. |
| `crates/docket-core/src/pull/carry/git.rs` | `GitGraph::open`, `commit`, `on_base_line`, `merge`, `changed`, `own`: cached base, ordered parents, isolated default merge, and diff endpoints. |
| `crates/docket-core/src/pull/receipt/store.rs` | `approval_pull`, `carried`, `receipts_with_lock`, `visual`, `merge_verdict`: exact approval first, validated receipt and visual predicate, successful carry before `Allowed::Carried`. |
| `crates/docket-cli/src/pull.rs` | `lookup` / `show`: only the carried verdict maps to `approval_carried`. |

On a clean scratch edit, remove the `Merged::Clean` tree-mismatch arm from `clean_tip_merge` and use the same run command. Expect `carry_model` to reject `H0` with an edited tree and an approved `H1`; a build error is not the expected failure. Restore the arm and rerun until both binaries pass. Adjust the model only for intended changes and move the sync SHA only after confirming correspondence. Use `/maintain-formal-verification-skill` after unchecked changes to the covered paths.
