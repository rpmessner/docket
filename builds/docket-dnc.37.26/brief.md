# Brief: docket-dnc.37.26

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-allprojects on feat/docket-dnc.37.26-all-projects-both-panes. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-dnc.37.26 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-dnc.37.26 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.26/report.md, not inside this worktree. Then run `hc send t1fx "[docket-dnc.37.26 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.26/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Choosing **All projects** changes both panes. Owner, 2026-12-14: "the 'all projects' tab only seems to apply to the right pane, not the board, this is very confusing". Today it widens Questions and Pull requests to every project while Board, List, Graph, Timeline and Backlog keep showing one repo, with nothing saying which.


## Read first
- `AGENTS.md` and `tickets/docket-dnc.37.26.md` in this worktree (the owner's decision is its last note).
- `docs/specs/docket.md` decision 44 (picker and scope table, "All projects combines Questions and Pull requests only") and decisions 40, 41 and 46 (epic map, focus, Graph opens on a graph).
- `crates/docket-window/src/scope.rs`, `model.rs`, `view.rs`, and how each ticket view takes its repo: `board.rs`, `list.rs`, `graph.rs` and `graph/`, `timeline.rs`, `backlog.rs`, `overview.rs`.


## Tickets
docket-dnc.37.26. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `codebase-design` before coding: today a ticket view reads one repo's model. Decide the seam for "the set of repos in scope" once, so each view iterates groups instead of each view learning about scope separately. Report the design in a few lines.
- `tdd` at that seam and rendered tests at 658 and 1198 with three made-up projects. `principles` (state-machine-skeleton for scope changes; don't over-abstract: views that differ stay separate functions). `ui-patterns`, `ux-critique` on your captures.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against adba5099008060403afbdafd38f49d23fab1415a: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Owner (docket-q-1c15d65e5d64f316): both panes follow. With All projects chosen, Board, List, Graph and Timeline show every project, grouped by project.
- Grouping: one section per project, headed by the project name with its counts, in the picker's order; a project with nothing to show in that view is omitted from it. Ticket IDs already carry the repo prefix; do not add more decoration.
- Board: per project section, that project's lanes (or its epic tiles when it has three or more epics, as today). List and Backlog: one list, grouped by project. Timeline: one shared date scale, rows grouped by project.
- Graph: a dependency graph is per epic, so in All projects the Graph shows the epic map with tiles grouped by project and opens the chosen epic's graph as today. This is the one place All projects starts on tiles; say so in the Try it. Cross-repo blockers keep their existing treatment.
- Choosing a single project restores that project's saved view, as decision 44 says today. The right pane's behaviour is unchanged.
- Actions on a ticket (Mark go, Backlog, close, open) act in that ticket's own repo.
- If a view cannot be done well within this ticket, do not ship a half view: finish the others, leave that view on the selected project with a plain line saying "Showing <project> only", and say so in the report.


## Scope and boundaries
- Allowed: `crates/docket-window/` and `docs/specs/docket.md`. Protected, do not change: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`. Functions stay under the lint's 100 lines. Commit hooks must pass; never `--no-verify`.
- This is the owner's working desktop and it was overloaded today. Heavy commands run one at a time within your build, with `nice -n 19` and `CARGO_BUILD_JOBS=4`; no parallel test loops, no repeated full suites. Focused tests while working, the full gate once at the end. Do not put the ticket label on scratch terminals.
- Scratch windows follow AGENTS.md (workspace 15, silent, closed and checked before reporting). Never drive, capture or close the owner's own window. Captures use made-up data only.
- Sibling builds in `crates/docket-window`: docket-history (mouse back and forward: `history.rs`, `navigation.rs`; scope changes are history steps there), docket-badges (top bar in picker mode: `scope.rs`), docket-gostate (Go wording), docket-timeline (Timeline rows, about to merge: `timeline/view.rs`), docket-nogap (no ticket outside Go and Backlog: core, CLI and the window's Go grouping). Merge `origin/feat/docket-dnc.37.3-split-desk` before your final gate.
- The ticket file in this worktree is already the right version; do not copy ticket files from anywhere else.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-dnc.37.26 devserve up`; otherwise use the launch owner docket-allprojects. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-dnc.37.26/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Done when
- With three made-up projects and All projects chosen, rendered tests at 658 and 1198 show Board, List, Timeline and Backlog grouped by project and the Graph's grouped epic map; choosing one project restores its saved view.
- An action on a ticket in a non-selected project lands in that project's repo (test).
- Before and after captures (made-up data) of the Board and List under All projects; spec decision 44 updated.
- `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exits 0.
- A `## Try it` block for the owner.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
