# Brief: docket-dnc.37.19 — Decisions tabs change size abruptly when the pane gets narrow

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-tabrow on fix/docket-dnc.37.19-tab-row. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.37.19 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.19/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.37.19 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.19/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: 5aa1ac3c8ddcdd617575dfb928bc3506a788f770 (feat/docket-dnc.37.3-split-desk; you are already on your branch in this worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never drive, resize or capture Ryan's own window. Never ask, answer or mark anything in his real repos; use scratch repos.
- One commit per shell command where lint configuration differs; plain add-then-commit lines are fine.
- A safety hook refuses owner actions unless the target is plainly a scratch git repository outside the owner's config. For probes: scratch repo at a literal absolute path in its own command, no shell variables or command substitution in paths, XDG_CONFIG_HOME set to a literal isolated folder, a recording hc stand-in first on PATH. For any PTY probe set SHELL=/bin/sh.
- The same hook refuses a shell script that writes a file when it cannot tell the destination. Write files with your file tool, or one literal destination per command.

## Goal
Dragging the divider never makes the Decisions tab row jump. The ticket (in this worktree, uncommitted: commit it first) is the scope and quotes the owner.

## Where it is
`decision_tabs` in crates/docket-window/src/view/panes.rs: below 490 px of pane width it switches to 12 px text, zero padding and gap, justify-between and 18 px dots. That switch was added when a fifth tab (Your steps) stopped fitting at the 300 px divider minimum.

## This build has two stages. Stop after the first.

### Stage 1: candidates for the owner to pick
Render three candidates, each at 300, 420, 489, 491 and 658 px of Decisions pane width, with a fixture that has counts on every tab including a two-digit one and a long Answered count such as (56):
- (a) The row scrolls sideways at one text size; the active tab is kept in view; a fade marks a cut edge.
- (b) Tabs that do not fit collapse into a "More" control at the right, which carries the sum of their counts and opens a small menu listing them with their own counts. The active tab is always shown in the row.
- (c) Shorter labels at every width so no switch is needed (for example Questions, Steps, Pulls, Go, Answered), at one text size.
Build them behind a test-only switch or as throwaway variants: quick, real components and theme, not polished. Capture each at the five widths. Run ux-critique on the captures (include discoverability of hidden tabs, target size, and whether a count that needs the owner can be missed). Write the report with the captures, the critique per candidate and your recommendation, send the path, and wait.

### Stage 2: after the coordinator relays the owner's pick
Implement the chosen one properly, remove the others, and finish the acceptance list: one text size at every width, no size change at any threshold, counts visible, keyboard and click unchanged, a rendered test that drags the divider across 490 and asserts the tab text size and height do not change. Captures at 300, 490 and 658. Gate.

## Decisions already made
- No font size change with width, whatever is chosen.
- Reuse existing menu or scroll components if the window has them; say which.
- Another build (docket-ir2) is adding an entry to the repo row at the top of the window: stay within the Decisions tab row.
- No lint or protected file changes. Spec line for the chosen behaviour.

## Skills
prototype (UI branch) for stage 1; ui-patterns; ux-critique; ux-laws; tdd for stage 2; verify-before-claiming; code-review against the base.

## Report back
Stage 1: /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.19/report.md with captures beside it named cand-a-300.png and so on. Stage 2: report-r2.md with commit SHAs and gate tail.
