# docket-4kb.23 — Graph epic jump menu

Branch `fix/docket-4kb.23-jump-menu` is clean, two commits ahead of `origin/feat/docket-dnc.37.3-split-desk` (fetched and merged: already up to date at a5f7de3).

- 6ee75c94ebd8fa0afd47f59b939707ee858710f5 — Graph fix and window regressions
- 31255d87a88a62b390da53ce30e5ca958241b685 — redraw sweep tests

## Cause and reproduction

`Shell::install` invalidates the graph even when a snapshot contains the same tickets. `Viewport::prepare` unconditionally dismissed the jump menu when rebuilding diagrams. A changed live build set or refreshed question snapshot also invalidates diagrams. Motion alone did not reproduce it. Removing only the rebuild dismissal made the reproducer pass with the focus guard still active. No evidence that the Graph root took focus in this sequence.

On a5f7de3 with the input test added, `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 /usr/sbin/mise exec -- cargo test -p docket-window --locked jump_to_epic` produced:

```text
test input_tests::board_lanes::breadcrumb::jump_to_epic ... FAILED
menu gone at frame 12
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 553 filtered out
```

The 1198px split window has a live Building child. The test presses the counter, advances 80 ms and redraws before release, keeps the pointer over it, checks pending motion and advances 24 frames of 70 ms each. Frame 12 installs the same project from disk. Without that refresh, animated frames alone passed. With it, the original code lost the menu at exactly that frame in focused and split layouts.

## Fix and checks

`crates/docket-window/src/graph.rs` now reconciles the menu after a rebuild. `graph/breadcrumb/jump.rs` tracks the highlighted epic ID alongside its row, uses the existing menu machine to move the highlight if peers reorder, and dismisses if the target ceases to be a peer. Kept actual focus departure and hidden-view dismissal; no focus or visual changes. Tests cover item click, Enter reopening after choice and Escape, arrows, Space, outside press before release, switching to List and back, switching project and back, and removing a preceding epic during keyboard navigation.

All 15 focused checks passed. Each of these other menus stayed open through 12 timed redraws after real GPUI pointer input; no product edits needed:

- Right-click: Board ticket, List ticket, project chip, tab, question evidence, pull request, selected text and owner step command.
- Ticket reader Approval overlay.
- Local Projects picker and remote machine project picker. These and the right-click popup exhaust the `kit::menu_panel` callers.

Footer build limit was excluded as instructed. Pass on: keep open state separate from refreshed data; check a same-project snapshot arriving between opening and choosing, not just motion frames. No shared panel defect found.

## Review against a5f7de3d12923a8e0ec0ad565f48a89f28c9bf8f

- Standards: no open findings. Existing menu transitions and effects, private state, fixture-only input, no lint exceptions.
- Spec: no open findings. The failing refresh path is covered along with navigation and dismissal. No restyling or footer/step card implementation changes.
- Risk: stale row selection after reorder addressed by ID and verified by removing a preceding epic. No persistence, public API, wire, shared configuration or concurrency changes. No Critical or Important findings remain.

## Final gate

`CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 scripts/gate.sh` exited 0. Full log: `target/jump-gate.log` in the worktree.

```text
test result: ok. 556 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 145.55s
advisories ok, bans ok, licenses ok, sources ok
text guard ok (934 tests, 0 expectations)
Ran 10 tests in 0.281s
OK
```

`git diff --check` clean. Main checkout `docket check`: valid, no errors; unrelated uncommitted-ticket and claimed/nothing-running warnings. No terminals or scratch desktop windows started. Coordinator owns publication, installation and ticket close-out.

## Not verified

No interaction with the installed window or owner's records. GPUI window tests inject a snapshot through the real install path, not a live filesystem watcher. The exact event timing on the owner's machine is unknown. No browser preview, database, walkthrough or video applies to this native window.

## Try it

After installation, open Graph in a project with several epics and a Building ticket. Click the “N of M” counter and leave the pointer still through a project refresh while the dots move. The menu should stay open. Click another epic; check its title, then press Enter to reopen. Try Down and Enter, Escape, clicking outside, and leaving and returning via List or another project. The menu should not return on its own.
