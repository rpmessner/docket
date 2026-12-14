# Brief: docket-dnc.37.10 — Epic map on the Board: lane summaries per epic

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-boardmap on feat/docket-dnc.37.10-board-map. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.37.10 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.10/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.37.10 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.10/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: c6b56b38869027e364d5f0f9734f8bdcc08b631d (feat/docket-dnc.37.3-split-desk; you are already on your branch in this worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never drive or capture Ryan's own window; never read or write his real config or data folders. Scratch repos with separate XDG config, data and runtime folders at literal paths.
- One commit per shell command where lint configuration differs; plain add-then-commit lines are fine. Stage a conflict resolution in its own command, then a plain `git commit` in the next.
- A safety hook refuses owner actions unless the target is plainly a scratch git repository outside the owner's config. No shell variables or command substitution in paths. For any PTY probe set SHELL=/bin/sh.
- The same hook refuses a shell script that writes a file when it cannot tell the destination. Write files with your file tool, or one literal destination per command.
- The ticket file in this worktree is already the right version. Do not copy ticket files from anywhere else.
- Run the gate as `RUST_TEST_THREADS=4 scripts/gate.sh` with nothing else set. Tests must not read the real user config.
- Save captures under /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.10/evidence/, not under target/.

## Goal
The Board offers the same epic map the Graph has: at 20 epics the owner sees every epic's lane counts at a glance and focuses one to see its board rows at full pane width. The ticket is the scope.

## Read first, before designing
AGENTS.md; the ticket; docs/specs/docket.md decisions 40 and 41; README.md on the Board and the Graph; `crates/docket-core/src/graph/summary.rs` (`EpicGroup`, `Summary`); `crates/docket-window/src/graph/map.rs` (`Overview`: Map and Focus, filters, tiles, the transition test table); `crates/docket-window/src/board.rs` (`board`, `project`, `cell`, the Blocked only and Show Done filters, the List links from capped cells) and `crates/docket-core/src/graph/dashboard.rs`; /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.8/report.md, report-r2.md and report-r3.md.

## Decisions already made
- One map state shared by Graph and Board, not two copies: the same Map { filter, scroll } and Focus { epic } table drives both, so switching between Graph and Board inside a focused epic keeps the focus, and on the map keeps the filter and scroll. Extract what map.rs needs to share (state and tile layout) into a module both views use; do not duplicate the table. Decision 40's rule still holds: leaving for List or Timeline and returning restores what was showing; reselecting the active tab resets to the map.
- Board tile: name, progress, and the four lane counts (blocked, ready, building, done) in the Board's own lane colours and order. Same groups, filters and thresholds as the Graph map (map from three epics up; one or two open directly on the board they show today: say exactly what they show). Finished epics compress to a name and a total.
- Focus on the Board: that epic's board rows at full pane width, with the Board's Blocked only and Show Done filters and the List links from capped cells working unchanged inside focus. The same "Epic map" control and Escape return.
- Tickets with no epic ("No project" on the Board today): say where they go on the map (recommendation: one tile named as the Board names it, in the group its counts imply).
- Selection must not look like an action: filters use the outline treatment already in `Theme::filter`.
- `ui state` and `ui send` cover the Board's map and focus with the same fields and commands as the Graph's; additive only.
- Sibling builds are changing the window now: cross-epic blocker links on the Graph map (docket-dnc.37.9, which edits `Summary` and tiles in map.rs), a project picker replacing the repo buttons, and coordinator roles changing the top bar and status line. Expect a merge in map.rs and summary.rs; keep your extraction mechanical so it merges.
- Protected, do not change: lint tables, guard/, scripts/, clippy.toml, deny.toml, rustfmt.toml, crates/docket-platform/tests/boundary.rs. Functions stay under the lint's 100 lines: split, never allow.
- Theme colours only; product text says owner. Spec decision (use number 46; the coordinator renumbers at integration) and README.

## Skills
principles (state-machine-skeleton; do not over-abstract: share the state, keep the two tile renderers separate if they differ); tdd for the shared transitions; ux-laws and ui-patterns for the tiles; ux-critique on captures; verify-before-claiming; code-review against the base: Standards, Spec.

## Done when
Every acceptance box holds with evidence; rendered tests with real clicks and keys cover: 20 epics on the Board map, each filter, focus and return, Blocked only and Show Done and a List link inside focus, switching Graph and Board in focus and on the map, one-epic and two-epic repos, narrow mode; the existing `wake::epic_map` and `pane_pulls` tests still pass; captures with made-up data (20 epics, 2 epics) at 658 and 1198, before and after; the gate exits 0.

## Report back
At the standing-rules report path (later rounds report-r2.md and so on): the shared state table and what was extracted, the rules chosen where this brief says "say", captures, tests, commit SHAs, gate tail, critique findings, a Try it block. Then send the path.
