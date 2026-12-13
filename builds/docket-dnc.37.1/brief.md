# Brief: docket-dnc.37.1 — Design pass: workflows and three navigation concepts

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-nav on design/docket-dnc.37.1-navigation-concepts. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.37.1 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.1/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.37.1 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.1/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: 108b5a3b96e572b098e3eca7fb6ef6a523dde0c3 (you are already on the branch in this worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.

## Goal
A design pass, not a build: no product code changes. Give the owner what he needs to choose a direction for the window's navigation and views. Read `docket show docket-dnc.37` (his words, the problems named) and `docket show docket-dnc.37.1` (acceptance). He said he is not wedded to any implementation and cares about "giving the user more surface area to see what they want at a particular moment", and wants the workflows analysed and supported by the design.

## Read first
AGENTS.md; both tickets; docs/specs/docket.md and docket.design.md (what the window is for: one window open beside Herdr, the owner decides, agents build); README "What the window shows"; the window's navigation table, bottom bar, repo buttons, Board (columns, the "+N more" cap), Graph, Timeline, Questions, Pull requests and card, drawer; the Theme module and the Omarchy colours file it reads (~/.local/state/omarchy/current/theme/colors.toml, read only); house skills ux-critique, ui-patterns, ux-laws, prototype (UI branch) under ~/.claude/skills (read them; information-architecture is owner-invoked: do not run it, but you may read it for vocabulary).

## Part 1: workflows from real use
- Source: ~/.local/state/docket/events.jsonl (and .1 if present), read only. It records screens shown, repo switches, clicks and what they hit, drawer opens, approvals; no typed text. Use `docket ui events --summary` semantics or parse the JSON lines directly.
- Produce: counts of screen visits and transitions (which screen follows which), repo switches per session, how often a visit to a screen ends in an action versus a bounce, sequences that repeat (for example notification → Pull requests → card → Approve), and dead ends (clicks on empty space, "+N more", back-and-forth between two screens). State the time span and the limits of the data (one owner, a few days, the tool changed under him).
- Add the jobs the log cannot show but the tickets and spec name: finding a ticket by words, seeing what is stuck, reviewing what closed, steering what agents build next (go marks, build limit), answering questions, approving merges, checking one project versus all.
- Output: builds/docket-dnc.37.1/workflows.md in the main checkout: a table of jobs (name, how often, today's path, pain), then the three or four that the design must make shortest.

## Part 2: three concepts
- Three structures that genuinely differ (for example: grouped sections with sub-tabs; a left rail with collapsible groups and a project switcher; a workflow-first home that routes to focused views plus a command palette). Choose your own three after Part 1; do not copy these if the data points elsewhere. Each must answer every problem in the epic: grouping (ticket things together, decision things together), room for sub-pages, a plain ticket list view (sortable, filterable; say how it differs from Timeline), a project selector that works at 20 projects (search, pinned, badges still visible, an "all projects" scope where it makes sense), Board filtering (including Done hidden until asked, and a way to see all of a capped column), and where Graph, Timeline, Questions, Pull requests, build limit and notifications sit.
- Each concept is one self-contained HTML file (inline CSS and minimal inline JS, no network, no external fonts or libraries) at builds/docket-dnc.37.1/evidence/concept-a.html, -b.html, -c.html in the main checkout: clickable enough to move between its main places, open the project selector, toggle a board filter and open the list view, with realistic made-up data at realistic scale (20 projects, 150 tickets, 6 questions, 9 pull requests). Use the window's real palette and its real shapes (button radius, card style, type sizes) so it reads as docket, in the current dark theme, with a light-theme toggle in the mock-up chrome. A banner states it is a mock-up with made-up data. Names of people: use "the owner".
- For each: walk the top workflows from Part 1 counting steps against today; list what gets worse; run ux-critique on the rendered page (open it headlessly or in a scratch browser window on workspace 15 silent and close it; capture a PNG of each main state to builds/docket-dnc.37.1/evidence/).
- Output: builds/docket-dnc.37.1/concepts.md: one section per concept (idea in two sentences, structure as a tree, workflow step counts, critique findings, risks, rough build order in slices that each land something usable), then a comparison table and your recommendation with the reason.

## Boundaries
No changes under crates/. No new dependencies. Commit only your notes if you keep any in the worktree; the deliverables live under builds/docket-dnc.37.1/ in the main checkout (the coordinator commits them). Do not open the owner's window or drive it; read `docket ui state` only if you need a fact.

## Done when
workflows.md, concepts.md, three HTML files and their captures exist and open; each acceptance line in the ticket is met except the owner's choice.

## Report back
Write the report at the standing-rules path: a half-page summary (top workflows, the three concepts in a line each, recommendation), paths to everything, what you could not determine. Then send the report path.
