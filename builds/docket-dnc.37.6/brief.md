# Brief: docket-dnc.37.6 — Design pass: Graph and epic navigation at 15 to 20 epics

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-epics on design/docket-dnc.37.6-graph-at-scale. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.37.6 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to ~/dev/utils/docket/builds/docket-dnc.37.6/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.37.6 report] ~/dev/utils/docket/builds/docket-dnc.37.6/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: 98bb7a8b724b9c0bea0a200cbb9b013a65b1e43d (current main; you are already on the branch in this worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never ask, answer or mark anything in Ryan's real repos; use scratch repos.

## Goal
A design pass, not a build: no product code changes. Show the owner how the Graph and the Board's epic rows hold up at 20 epics, as mock-ups he can open and choose from. Read `docket show docket-dnc.37.6` (his words, the options to consider, the constraints) and `docket show docket-dnc.37`.

## Read first
AGENTS.md; both tickets; the two navigation notes under notes/ and the earlier mock-ups in ~/dev/utils/docket/builds/docket-dnc.37.1/evidence/ (reuse their palette, shapes and made-up data conventions; concept B, Split desk, is the chosen frame: the ticket pane is about 65% of the window); the Graph view (layout, the "humming" motion, Mark go, node toggles, zoom and drag), the Board's epic rows and progress bars, Timeline; the interaction log ~/.local/state/docket/events.jsonl, read only, for how the Graph is used (node toggles, zoom, drags, Mark go); house skills ux-critique, ui-patterns, ux-laws, prototype (UI branch).

## Produce
- A short problem statement with evidence: render or describe today's Graph and Board with 20 epics of realistic shape (6 finished, 8 idle, 4 active, 2 blocked on each other; 300 tickets) and say what breaks first: height, edge tangle, finding active work, finding what is held up, cost of Mark go.
- Three concepts that differ in structure, each one self-contained HTML file (inline CSS and minimal JS, no network), clickable, in docket's palette with a light toggle, at the ticket pane's width inside a Split desk frame, with that 20-epic data: builds/docket-dnc.37.6/evidence/concept-a.html, -b.html, -c.html in the main checkout. Draw from the ticket's options (collapse finished and idle epics, an epic index or rail, filter by epic or state, focus on one epic and its neighbours, a zoomed-out overview) and from what the log shows; each must cover both Graph and Board, keep go marks and ready work visible at the overview level, show where "Mark N go" (docket-dnc.37.7, being built now: per epic and for the whole view) sits, and keep the subtle factory motion without it becoming noise at this scale.
- For each: walk three jobs (find what is ready and unmarked; find what is held up and by what; review what an epic finished) counting steps against today; what gets worse; a ux-critique of the rendered page with PNG captures of each main state in the same evidence folder.
- notes: write the analysis to the path `docket doc path note research graph-at-scale` returns, in this worktree, and commit it: problem, the three concepts (idea, structure, step counts, critique, risks, build slices that each land something usable), comparison table, recommendation.

## Boundaries
No changes under crates/. No new dependencies. Do not open or drive the owner's window. A scratch browser window, if needed, on workspace 15 silent and closed.

## Done when
The note, three HTML files and captures exist and open.

## Report back
Half a page: what breaks first, the three concepts in a line each, the recommendation, paths, what you could not determine. Then send the report path.
