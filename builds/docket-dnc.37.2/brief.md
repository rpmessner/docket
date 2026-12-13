# Brief: docket-dnc.37.2 — Board filters, a way into capped columns, a searchable ticket List

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-list on feat/docket-dnc.37.2-board-filters-list. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.37.2 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.2/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.37.2 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.2/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: 5dd4c1019b8c2d926b928dd77636bb08b0a95aec (current main plus the navigation tickets and design notes; you are already on the branch in this worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.

## Goal
The owner can hide Done until he wants it, narrow the Board to blocked work, open any "+N more" into the full set, and find any ticket (closed ones included) by words in a List view. Read `docket show docket-dnc.37.2` (the contract) and `docket show docket-dnc.37` (his words and the chosen direction, Split desk).

## Read first
AGENTS.md; both tickets; notes/2026-12-13-research-navigation-concepts.md section B and notes/2026-12-13-research-navigation-workflows.md; the mock-up /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.1/evidence/concept-b.html and its captures concept-b-board.png, -done.png, -list.png, -blocked.png beside it (a reference for behaviour and layout, not code to port); the window's navigation table, Board (columns, cap, "+N more"), Timeline, drawer; spec docs/specs/docket.md on the Board and view state; house skills ui-patterns (empty and filtered-empty states, copy) and ux-critique.

## Decisions already made
- This slice lands in today's navigation: List is added beside Board, Graph, Timeline in the existing bar, in that order (Board, List, Graph, Timeline, Questions, Pull requests). The split pane, grouping and project picker are later tickets (.37.3 to .37.5): do not start them, but do not build anything that assumes a full-width view forever (the ticket pane will be about 65% wide: the List and Board must work at that width).
- Board: Done hidden by default; "Show Done" / "Hide Done" and "Blocked only" / "All work" toggles in the Board heading row, right-aligned, looking like filters (not primary buttons), with the active state obvious. Hidden Done gives its width to the other columns. A count of what is hidden stays visible ("Done 28").
- View state is declared in the window's state table, not ad hoc booleans: filters are per window and per repo, kept across repo reloads and screen switches, written to the window's own state file if one exists for such things, never to the repo.
- "+N more · View all M" in any capped cell opens List with that epic and status preset, shown as removable filter chips.
- List: one row per ticket (id, title, status, priority, epic, age, last change), virtualised or otherwise cheap for 2,000 tickets; a search box (words match id and title, case-insensitive, all words must match); status filter (open kinds on by default, closed off until asked or until arriving from a Done cell); sort by priority (default), age, last change; click or Enter opens the drawer; keyboard: / focuses search, Escape clears it. No text is logged from the search box to the interaction log (log that a search happened and the result count only).
- Empty and filtered-empty states have their own copy and a "Clear filters" action.
- Product text says owner; theme colours only. A sibling build (docket-dnc.34, repo health messages on these screens) merges before or after you: keep edits to shared view code small.
- Protected: lint tables, guard/, scripts/, clippy.toml, deny.toml, rustfmt.toml, crates/docket-platform/tests/boundary.rs.

## Skills
tdd for filter state, the search match and the List's rows; ux-critique on captures; verify-before-claiming; code-review (Standards, Spec) against the base.

## Done when
Acceptance in the ticket except the owner's own walk; tests cover: Done hidden by default and shown on request, Blocked only, state kept across reload and screen switch, "+N more" preset, search matching, sorts, closed tickets reachable, empty states, no search text in the log; `scripts/gate.sh` passes; scratch window on workspace 15 silent, closed and verified.

## Report back
What changed, tests, commit SHAs, gate tail, critique findings fixed or open. Captures as PNG under builds/docket-dnc.37.2/evidence/ in the main checkout with made-up data: board-before, board-after (Done hidden), board-done-shown, board-blocked-only, list, list-search, list-from-more, list-empty, and one at about 65% width. Then send the report path.
