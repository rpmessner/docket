# docket-4kb.9 — Grouped with buttons

Backlog now counts and lists every Backlog ticket, with New, not decided above Kept in Backlog. Work approvals still lists the same new proposals. Both lists use the same decision buttons and owner write path. Approving a child separately still grants just that child approval. Approve epic + N grants the epic and reopens N eligible new descendants under it. The row reports how many stay behind. Kept and incomplete descendants remain in Backlog. One Undo restores the reviewed set or refuses if that would overwrite a later decision.

All projects groups Backlog by checkout. Each row and Undo target that checkout, even with repeated ticket numbers. Work approvals under All projects still asks you to choose a project first. Kept rows retain approval, stale-close confirmation, reasons, parent number copying and applicable inherited approval controls.

## Evidence

Captured: fc0a46123a261ad082f3d2939200f7b954163b76 14bd63251a145354167d40996a46e94e14743858

- backlog-658: `evidence/backlog-658/before.png` and `evidence/backlog-658/after.png` (658 × 1240).
- backlog-1198: `evidence/backlog-1198/before.png` and `evidence/backlog-1198/after.png` (1198 × 940).

Whole GPUI windows rendered offscreen at 2× and uniformly resized to logical pixels. Both sides use the design fixture: one new epic, eight new children, two kept tickets and closed history. Recaptured both sides after integration; the base used an isolated source archive with the test fixture only. Before: Backlog 2, Work approvals 9. After: Backlog 11, groups 9 and 2, Work approvals 9. Differences from each picked `all-marked.png`: none. ImageMagick `compare -metric AE` returned 0 pixels at both widths.

Four headless tests failed before implementation (count 2 vs 11, missing actions, absent grouped layout). The final focused `new_decisions` run passed all 10. Geometry tests at 548, 658 and 1198 measure 160-character unbroken titles and IDs through `docket-dnc.37.17`, checking character positions, row bounds, aligned nonwrapping buttons and ≥16 px clearance. The text column wraps; the two controls stay side by side. When a kept row has a third inherited-approval control the group uses a fixed vertical arrangement.

UX critique: composition passes for balance, whitespace, rhythm and grouping; headers and dividers keep the right-aligned actions attached to their titles. Affordance passes for clickability, visible group state, action clarity and discoverability: only the epic action is filled, its count is explicit and neither decision requires hover. No changes from the pick. Brand lens skipped (no brand brief).

## Standards

Reviewed against 7f8413e5b1b02374f39e535c524f86781cb5ea55 and rechecked the feature diff against fc0a461 after integration. Reused the Go state machine, ticket transitions, owner checks, staged edits and rollback. No new lifecycle, lint suppression, configuration or dependency. Fixed minor clippy findings and adopted the merged Go store constant. No open findings.

## Spec

The first full gate caught a missing parent number action on kept children and the lost stable approval target for finished-epic ordering. Restored both; the two regression tests and the whole gate passed. No remaining spec findings. The new row controls affect the two lists; the separate reader’s single-ticket menu is unchanged.

## Risk

The key safety condition is that the owner approves exactly the displayed set or nothing. `approve_new_epic` calls `store::owner` before writing, rechecks eligible IDs and ticket hashes under the common store and checkout locks, stages all ticket edits and publishes one Go mark. No new agent, CLI or wire route. The only production caller is the owner window; no role-less path can grant it. Undo checks saved bytes, the original grant, separate child decisions and later dependents before restoring. No new storage format. Fixed stale in-memory hashes found by immediately approving an inherited child separately, before a watcher reload.

Real repository tests and GPUI clicks passed (proof levels 4 and 5):

```text
epic_preview_requires_owner_and_exact_unchanged_membership ... ok
epic_preview_empty_or_all_kept ... ok
epic_preview_excludes_kept_and_incomplete_at_any_depth ... ok
epic_approval_and_undo_refuse_unwritable_child_before_any_edit ... ok
grouped_all_projects_routes_to_the_second_checkout ... ok
grouped_actions ... ok
grouped_work_approvals ... ok
```

No open Critical or Important findings on any axis. Cheapest recheck: the focused command below.

## Try it

From this worktree run `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 cargo test -p docket-window --locked --lib new_decisions`. For whole-window images set `BACKLOG_SHOTS` to a new empty absolute directory before running it. The fixture seeds temporary Git checkouts automatically; no database or live ticket edits. This is a native app, not a browser preview: no unit, URL, walkthrough JSON, recording or video.

After coordinator installation, choose Tickets → Backlog. Compare the total to the two groups. On a disposable new child, choose Keep in Backlog: the total stays fixed and the epic’s number drops by one. Undo, then approve the epic: eligible children leave with it. One Undo brings them back. Do not use live work for a trial approval.

## Verification and handoff

Final `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 scripts/gate.sh` exited 0 at 14bd632. Rust summaries total 832 passes including 473 window tests, 0 failed or ignored. Log: `.pi/gate-fc.log` in the worktree. Main checkout `docket check` valid, no errors; unrelated finished-epic and claimed/nothing-running warnings. Clean worktree, `git diff fc0a461...HEAD --check` clean.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
text guard ok (840 tests, 0 expectations)
Ran 10 tests in 0.258s
OK
```

Commits:
- fdd1ea610aa3d085afb19daf993cb63198bc0e44 core approval and Undo
- 7c8d62b5f3e323ef094cc17855a71fd2fd58097d window, tests and spec
- 06cd4ca78c07662bf7a25e53b888310172364642 retained parent copying and approval target
- c5b604a6f8c27f56d2f12682aafb266fded115f6 requested integration merge
- 14bd63251a145354167d40996a46e94e14743858 merged store constant

Not verified: desktop deployment, live owner data, macOS rendering or a process crash halfway through filesystem publication. Atomicity uses the repository’s normal locked-reader and rollback model, not a new crash-recovery journal. No test terminals or desktop windows started. Publication, installation and ticket close remain with the coordinator.
