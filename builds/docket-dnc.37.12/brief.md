# Brief: docket-dnc.37.12 — Drag the split divider

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-divider on feat/docket-dnc.37.12-drag-divider. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.37.12 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.12/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.37.12 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.12/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: 770415ad713b0a6dd319a98d1f7a83818fd24a88 (the split desk branch of open pull request 67, round 2, plus this ticket; this work is stacked on it; you are already on the branch in this worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.

## Goal
The owner can drag the line between the ticket pane and the decision pane to give either more room, and the window remembers it. Read `docket show docket-dnc.37.12`.

## Read first
AGENTS.md (state machine rule: a table plus a pure step returning effects); the ticket; crates/docket-window/src/desk.rs (the layout machine: SplitTickets, SplitDecisions, Focused and the narrow states) and where pane widths are computed (`ticket_width`, the 860 px narrow test); the Graph's drag machine and its pointer capture, as the house pattern for a drag; how the window persists its own state today (XDG state) and what `ui state` reports; /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.3/report-r2.md.

## Decisions already made
- The split is a share of the content width (default as today), stored in the window's state file, per window not per repo. Not in git, not in a ticket file.
- Dragging is a small state machine declared as a table next to the layout machine: Idle, Hover, Dragging; events press, move, release, cancel (Escape or pointer lost restores the starting share), double-click (reset). The layout machine's states are unchanged; the share is data they read.
- Minimum widths: each pane keeps enough for its narrowest usable content (find the real numbers from the Board's column and a pull request row with its Approve button; state them in the report). If the window is too small for both minimums the existing narrow mode applies, as now; the narrow threshold becomes "both minimums do not fit" only if that equals today's behaviour at the default share, otherwise leave the threshold alone and say so.
- The drawn divider stays one pixel; the hit area is about 8 px, shows the column-resize cursor, and gets a visible hover and dragging state from the theme's existing colours.
- Keyboard and control interface: `ui send split <percent>` and `split reset`; a key pair to nudge when focus is on the divider (it is focusable, with a visible ring). `ui state` reports the share.
- Resizing must not disturb either pane's scroll position or selection, and the Graph re-fits only if it was at its default view.
- Do not change the pull request or question content. Protected: lint tables, guard/, scripts/, clippy.toml, deny.toml, rustfmt.toml, crates/docket-platform/tests/boundary.rs.

## Skills
tdd (rendered pointer tests: drag, clamp at both minimums, cancel, double-click, persistence across a restart of the test session, drag starting on the divider never pans the Graph); ux-critique on your captures; verify-before-claiming; code-review (Standards, Spec) against the base.

## Done when
Acceptance in the ticket; `scripts/gate.sh` passes; scratch window on workspace 15 silent with a scratch runtime, state and config, at 1198 x 689 and wide, closed and verified.

## Report back
The table, the minimum widths chosen and why, tests, commit SHAs, gate tail, captures under /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.12/evidence/ (default, dragged left, dragged right at each clamp, hover state). Then send the report path.
