# docket-p9m.8 report: carry approval across a clean tip merge

Complete. Branch `feat/docket-p9m.8-carry-approval`, HEAD `f8dedf9de99051a84da9143cc9b7ce2891f29536`. The integration tip `c314d2df` is merged in (`2ac885fb`, no conflicts).

## What changed

- **`crates/docket-core/src/pull/carry.rs`** (new): `carry(graph, head, approved, visual)` walks first parents back from H, at most 64 commits. Every commit it passes must be a clean tip merge: exactly two parents, the second on the base's first-parent line, and a tree equal to git's default merge with no conflict. It stops at the nearest approved head A. For a visual ticket it then refuses when the paths changed from A to H overlap the paths changed from the merge base to A. `NoCarry` names the reason and the commit that stopped the walk. The walk runs over the `Graph` trait.
- **`carry/git.rs`** (new): `GitGraph` does all reads, merges included, in a throwaway repository that borrows the real objects through `objects/info/alternates`. The throwaway repository has no refs, local config, global config (pointed at an empty scratch file), attributes (`GIT_ATTR_SOURCE` = empty tree, `core.attributesFile` = empty file), replacements or grafts. A committed `merge=union` attribute, `info/attributes` or a configured driver therefore cannot make a conflict look clean. Merged trees land in the scratch repository, never the real one. Nothing is fetched. The base ref is the cached `refs/remotes/origin/<baseRefName>`. In a linked project the code checkout's objects are read.
- **`Store`** (`receipt/store.rs`):
  - `Allowed::Carried { head, at }` is new.
  - `approval_pull` returns the exact-head approval, or a carried one when the exact check said `Stale`.
  - `merge_verdict` now runs `approval_pull`, then live freshness (linked Rule 5), then records only (step 4 before step 5).
  - `check_pull`, `approved_at_pull` and `provenance_pull` are unchanged and stay exact-head only, so the window and the Rule 1 model are unaffected.
  - Receipt listing is split out as `receipts_with_lock`; `best_with_lock` keeps its behaviour on top of it.
  - Visual is read from the ticket the head branch names. A branch that names no ticket is not visual. A named ticket counts as visual unless it reads `Visual change: No`; that covers missing, unreadable, unparseable and no answer.
- **`recorded.rs`**: `branch_ticket` shares the prefix lookup with `Recorded::load`.
- **`Verdict::ApprovalCarried`** (`approval_carried`) is new. `remote/pulls.rs` lists it with the other variants `provenance_pull` never returns.
- **CLI `pull show`**:
  - JSON gains `approved_head` only with `approval_carried`; `approved_at` is A's time; version stays 1.
  - Every other answer keeps its exact six keys (`skip_serializing_if`).
  - The text output reads `Approved by owner for A, carried to H: every commit since is a clean merge of the base branch`.
  - Exit code 0.
  - Linked freshness is now read when `approval_pull` succeeds (it used to need an exact receipt).
- **verify-merge**: three new `carry-*` CLI cases with real commits. The shell and Pi guards are classified `not enabled` or `enabled`, the same way as records merge. `SKILL.md` documents the reason, the tests and two new deliberate weakenings.

## Evidence

- Final gate, run from the main checkout at `f8dedf9d`:
  `timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.8 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`
  → `check_gate docket-p9m.8: ok` / `gates feat/docket-p9m.8-carry-approval: ok`.
  - The first run failed `platform_names_stay_in_platform` because `git.rs` used `/dev/null`.
  - It now uses an empty file in the scratch repository (`f8dedf9d`).
  - Gate log from the failed run: `builds/docket-p9m.8/gate-fail-1.log`.
- `crates/docket-core/tests/carry.rs` runs 13 tests against the real `Store::merge_verdict` in temporary repositories:
  - Table, "Mergeable, behind": still `owner_approved` at A.
  - Table, "clean, no visual overlap": `Allowed::Carried{A, A's time}`, and the same head still reads `stale` through `check_pull`.
  - Table, "visual overlap": `stale` (`NoCarry::Pictures(["a.txt"])`). The same merge carries for a `Visual change: No` ticket and for a branch that names no ticket.
  - Table, "git stops": a hand-resolved conflict is `stale` (`Conflict`).
  - A chain of two clean tip merges carries, and carries from the nearest approved head.
  - No carry: one extra edit (`Edited`), an extra commit (`NotMerge`), a rebase (`NotMerge`), a second parent off main's first-parent line (`OffBase`), a committed `merge=union` attribute and a configured `keep` driver (git merge is clean, the verdict is `stale`), a missing base ref and an unknown head.
  - A carried approval comes before records only: the file list is not read. When the approval does not carry, records only still applies.
  - Linked project: carries from the code checkout, and Rule 5 still refuses `base_behind`.
- `pull::carry::tests`: 5 unit tests of the walk over an in-memory graph, including the 64-commit limit and visual being read only after the chain is clean.
- CLI `crates/docket-cli/tests/receipt.rs::a_clean_tip_merge_carries_the_approval_and_names_the_approved_head`, with the fake gh:
  - JSON is exactly `{version, pull, head: H, approved: true, approved_at: A's time, reason: "approval_carried", approved_head: A}`, and the text line names both heads.
  - An extra commit reads `stale` with the six keys unchanged.
  - The approved head itself reads `owner_approved`.
- Deliberate weakenings, each dropped afterwards:
  - Removing the tree comparison fails `a_merge_with_one_extra_edit_is_stale`.
  - Skipping the off-base check fails `a_second_parent_off_mains_first_parent_line_is_stale`.
  - Running `merge-tree` in the real repository fails `a_local_merge_driver_or_attribute_does_not_make_a_conflict_clean`.
- verify-merge at `f8dedf9d`: `python3 -B -m unittest discover -s .agents/skills/verify-merge` OK, then the full script exited 0:
  - linked model 10080/386, records model 9072/96/594, 68 receipt cases, 3 carry cases, 0 mismatches.
  - Python, shell and Pi: switched. Records merge: enabled. Carried approval: **not enabled** on shell and Pi, as expected until dot-i65 lands.
  - 441 file sets, 137 command checks, 0 discrepancies.
- Test time: the first version cost the exhaustive `records_merge` model about 55 s, because each stale fake head went through a full carry attempt. That model went from 51 s to 108 s. `8753894b` checks that the head exists with one `git rev-parse` first, and the model is back to 51 s.

## Review findings

### Standards
- Fixed: `Result::ok` and `fs::write` (both disallowed) were replaced with `io::Result` throughout `GitGraph` and the `Graph` trait.
- Fixed: `/dev/null` violated the platform boundary (caught by the gate).
- Fixed: `Store::carried` was public without a caller outside the module; it is now private.
- Open: none. Workspace clippy (`-D warnings`, all targets and features), fmt, `guard-text.sh` and the lint floor pass inside the gate.

### Spec (ticket docket-p9m.8; spec decisions 9, 12, 13, 14 steps 3-4, 17; the table; Carry and No carry checks)
- Every table row and every No carry case is covered as listed above.
- Decision 17 ("carries merge-types' review-clean evidence") is **open, with nothing to carry yet**. Docket has no review-clean or type evidence today (no `type_personal` or review-clean code exists). `Allowed::Carried` is a distinct owner-approval variant that a later merge-types step can treat as owner Approve for protected paths and one-way doors. When docket-bzn/sux add review-clean evidence, they must carry it across the same chain.
- Builder's choices:
  - The chain limit is 64 commits.
  - The nearest approved head wins.
  - A named ticket that cannot be read counts as visual, so it is refused only when the paths overlap.
  - A branch that names no ticket is not visual.
  - With several merge bases, "the pull request's own paths" is the union across them.
- Unrequested scope: none. The window (decision 24) is unchanged and still shows only exact-head approval.

### Risk (wire format, merge policy)
- Wire format: the only changes are the new reason and the optional key. The CLI test and verify-merge confirm every other answer is unchanged. Guards that check the key set or the reason list refuse `approval_carried` (verify-merge: `not enabled`). This is expected until dotfiles dot-i65 and skills sk-czw land, so a carried pull request cannot be agent-merged before then.
- Open, for the owner (not fixed; the spec chose this): the carry trusts the **local cached** `refs/remotes/origin/<base>`. Anything that can write local refs could point the cached base at a commit that is not on GitHub's base, then "tip-merge" it and get `approval_carried` for content the owner has not seen. This is the same trust records merge already places in cached `origin/<default>:docket.toml`. A follow-up could corroborate the second parent against GitHub at merge time (for example `gh api repos/<slug>/compare/<second>...<base>`), as linked Rule 5 does for freshness.
- Concurrency and persistence: no new writes to the real repository or the receipt store. The scratch repository is a `TempDir`, removed on drop. Receipt listing semantics are unchanged (any bad entry invalidates the listing, and a carry fails closed to `stale`).
- Cost: a linked pull request whose approval carries computes the carry twice per `pull show` (once to decide whether to read freshness, once in `merge_verdict`). That is a few git processes.

## Merge Danger

- New verdict reason `approval_carried` and key `approved_head`. The dotfiles merge hook and skills close-out refuse unknown reasons and key sets, so until dot-i65 and sk-czw land, a carried pull request is refused by the guards. That is safe, but it still needs a fresh Approve. Tell both coordinators the shape when this merges: `approved_head` is the 40-hex approved commit, present only with `reason: "approval_carried"`; `approved_at` is that commit's approval time.
- `merge_verdict` order changed: a stale head is checked for a carry before records only.

## Remaining work

- Decision 17 evidence carry once merge-types evidence exists (see Spec).
- Optional hardening: corroborate the carried second parent against GitHub (see Risk).
- The sync line in verify-merge `SKILL.md` is not advanced; the maintainer advances it after the correspondence check.

## Commits

- `9daab81d` feat(docket-p9m.8): carry approval across clean tip merges
- `a022878a` test(docket-p9m.8): verify-merge carry cases and weakenings
- `8753894b` perf(docket-p9m.8): check the head exists before building the carry graph
- `2ac885fb` merge of integration tip `c314d2df`
- `f8dedf9d` fix(docket-p9m.8): isolate git config with a scratch empty file, not /dev/null

Gate commands recorded (in order, passing at `f8dedf9d`):
1. `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`

No test sessions or terminals were started; nothing to `hc kill`. No Try it: nothing a user sees changes in the window, and the CLI output is covered by tests.
