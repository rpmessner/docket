# Brief: docket-dnc.8 — the Graph screen

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-graphview on feat/docket-dnc.8-graph-screen. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.8 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.8/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.8 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.8/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
The Graph page of `docket ui` draws each project's dependency graph from the core's layout, and Ryan can pan, zoom and click a ticket to see what it connects to.

## Read first
AGENTS.md; `docket show docket-dnc.8` run in /home/rpmessner/dev/utils/docket; docs/specs/docket.md and docs/specs/docket.design.md; crates/docket-window and crates/docket-core/src/graph* as merged; builds/docket-dnc.7/report.md for what the first window build learned. Spec decisions 23 and 24. mod/main.js `graph()` and mod/graph.py are the accepted prototype for how it looks (read only). `docket graph --json` shows the data you draw.

## Tickets
docket-dnc.8. Do not edit ticket files in this worktree. Report discovered work rather than creating tickets.

## Skills
- `tdd`: pan, zoom limits and zoom anchoring on the view state without a window; a test that no edge segment crosses a card for the largest real-shaped fixture.
- `ui-patterns` for states and copy; `ux-critique` on your own renders before reporting.
- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 13295090a776ff10bd92116151518d0b229b66ff: Standards then Spec, plus Risk where you change the core's projection. Run the axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Two window builds run in parallel: docket-dnc.18 (board, replaces the Dashboard view) and docket-dnc.8 (Graph screen). Keep each screen in its own module and file; keep edits to shared window files (lib.rs, navigation, theme) to the fewest lines; do not reformat or reorder what is there. A third build (docket-dnc.17, command-line help) is rewriting the CLI's argument handling: do not touch crates/docket-cli. The coordinator merges main into your branch later.
- The window holds no ticket logic: columns, rows, layout numbers and states come from docket-core. Screen state that has modes is declared with docket-fsm.
- Lint exceptions: none, and the pixel-arithmetic baseline is zero. Do not touch the lint tables, guard/, scripts/, clippy.toml, deny.toml or rustfmt.toml. If you believe a protected change is needed, send the exact sites and reasons as one question, early.
- Ryan looks only at finished screens. You may launch the window on this desktop to check it and must close what you open; never send key presses or pointer input to the display, and never capture the screen. Produce offscreen GPUI renders (as the docket-dnc.7 build did; see its report at builds/docket-dnc.7/report.md) for the real dotfiles, skills and docket repos at 1300x700 and at 800x500, look at them critically yourself, fix what looks wrong, and list the render paths in a progress message `hc send t1 "[<ticket> progress] renders: <paths> at <sha>"` as soon as the screen shows real data. The coordinator captures the live window and sends findings back.
- The real config is ~/.config/docket/config.toml (three repos). Read real repos only; never write to them.
- New tests are Rust tests. You are on a model pi has no catalogue entry for (gpt-6.3-astra): hand off early at a green point if you see context trouble.
- Port the logic, leave the prototype's cruft.
- The empty-state copy on the ticket says "are on the Dashboard": write "are on the Board" (decision 22a renamed it).
- Pixel maths is where the float lints bite: expect to need integer or fixed-point geometry, or the one early question described above.
- An epic picker or stacked epics is your choice; say which and why.

## Scope and boundaries
crates/docket-window, crates/docket-core where the projection needs extending, Cargo.lock, test fixtures. Do not touch crates/docket-cli or mod/.

## Browser checks
None.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit, at a green point, with a precise list of what remains. A partial report must say partial.

## Done when
Every acceptance box on the ticket holds except Ryan's own check (the coordinator arranges that). `scripts/gate.sh` passes.

## Report back
At the standing-rules report path: what changed, evidence for each acceptance line, render paths, review and critique findings (fixed and open), remaining work, commit SHA(s), final gate output. Say plainly what you could not verify. Then send the report path as specified above.
