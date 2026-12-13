# docket-dnc.18 — Board

Ready for coordinator capture and Ryan’s use. Run `/home/rpmessner/dev/utils/docket-board/target/debug/docket ui` (rebuilt at `711bd25f00d9a8d492b0615b9b983350211b08f8`). Select docket at 800×500 for compact facts, then widen for full dates and blocker IDs. Scroll skills or dotfiles to the bottom: the four counts stay put while No project and the finished summary come into view.

## Changes and acceptance

- `89f0d7e` replaces the three-column view with `crates/docket-window/src/board.rs`. Core `graph/dashboard.rs` groups tickets, counts all four states before hiding completions, keeps Ready ordering and shows the three most recent completions per active row with +N more. It supplies row progress, copy and layout constants. The existing navigation machine still drives preview and project selection. The bottom bar says Board. No drag or writes.
- Empty cells use a dash. An empty repo or all-finished board says “No open work.” once. The finished projects share a single horizontally scrollable line. Loading, missing config and partial read failures retain the existing shell behavior.
- `711bd25` fixes both coordinator findings. At 800×500, equal columns and truncated titles, no overlap. GPUI measures the actual metadata line and chooses full copy, compact copy or ID. Building shows positive unblock count or ID only; open blockers remain in the preview.
- Five Rust tests in `crates/docket-core/src/graph/dashboard/tests.rs` load fixtures without GPUI: one project and recent dates, several projects with cross-project blockers, parentless priority and live labels, all projects done, Building with open blockers. The window model test covers a healthy empty repo next to a failed repo. Saw missing fields, incorrect order/collapse and contradictory Building metadata fail before fixes.
- I reviewed the real three repos offscreen. The coordinator reviewed the first renders and will capture the final live window. I did not capture the display, exercise the live compositor or verify Ryan’s own use. No open build blockers.

## Offscreen evidence

Directory: `/home/rpmessner/dev/utils/docket-board/target/board-render/` (temporary GPUI headless harness, not shipped). Final files:

- `dotfiles-1300-1x.png`, `dotfiles-800-1x.png`
- `skills-1300-1x.png`, `skills-800-1x.png`
- `docket-1300-1x.png`, `docket-800-1x.png`
- `{dotfiles,skills}-{1300,800}-end.png` after scrolling in the headless test window. All four frames changed while the first 94 pixel rows stayed byte-identical. Last Ready cards and finished summaries are reachable. Files without `-1x` or `-end` are earlier 2× proofs at 89f0d7e.

Typography: Important, fixed. At 800 the second line lost the blocker or date to ellipses. Now docket shows e.g. “blocked by 1” and “closed 12-13”. Information density: Important, fixed. Building no longer contradicts its heading. Counts, progress, dashes and Done cap matched the mock-up; no other blocking visual issues. Long finished summaries need horizontal scrolling at 800.

## Review against 13295090a776ff10bd92116151518d0b229b66ff

### Standards — ready

Minor, fixed: moved remaining board-specific pixel sizes from `board.rs` into the core projection. No new screen mode, lint exception, dependency, protected file or CLI change. No issues deferred.

### Spec — ready for user check

Two Important metadata issues above fixed in `711bd25` (`board.rs::metadata`, `dashboard.rs::detail`). Verified decision 22a and ticket states against fixtures and renders. Full drawer and Graph implementation are separate tickets. Coordinator capture and Ryan’s evaluation remain external.

### Risk — ready

The old Rust projection shape changed (`graph.rs:2–3`); external Rust callers using the old fields would need updating. The workspace window was its consumer. CLI graph data uses the untouched graph builder and shared classification, not the board cap. Executable evidence: CLI graph tests `labels_override_status_only_for_live_terminals`, `graph_without_hc`, `unavailable_herdr_falls_back_within_one_budget` all passed (3 passed, 0 failed). Board fixture tests confirm counts include hidden tickets and live status does not discard preview blockers. No known in-workspace breakage. Did not assess out-of-repo Rust callers.

## Final checks

`git diff --check` clean, `docket check` returned `{"valid":true,"errors":[]}`, both commit hooks passed, worktree clean. `cargo build --locked` and `scripts/gate.sh` exited 0. Full output: `/home/rpmessner/dev/utils/docket-board/target/board-final-gate.log`. 70 Rust tests including doctests passed, zero failed; formatting and Clippy passed.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 4 crates)
text guard ok (68 tests, 0 expectations)
.........
----------------------------------------------------------------------
Ran 9 tests in 0.592s

OK
```
