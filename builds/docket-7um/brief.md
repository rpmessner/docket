# Brief: docket-7um

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-history on fix/docket-7um-mouse-history. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-7um --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-7um question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-7um/report.md, not inside this worktree. Then run `hc send t1fx "[docket-7um report] /home/rpmessner/dev/utils/docket/builds/docket-7um/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Mouse back and forward work like a browser across the whole window: every place the owner goes is a step, back returns to exactly the previous place, forward redoes it. Today "only some navigation changes are registering".


## Read first
- `AGENTS.md` and `tickets/docket-7um.md` in this worktree.
- `crates/docket-window/src/history.rs`, `navigation.rs`, `view.rs`, `overview.rs` and the input tests that drive back and forward.
- `docs/specs/docket.md`: search for history, back and forward.


## Tickets
docket-7um. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `diagnosing-bugs` first: build the table of navigation kinds (ticket tab, decision tab, project, epic map filter, opening and leaving an epic graph, stepping epics, opening a ticket or question, drawer documents) and whether each adds a history step today, from the code and from a scratch window with real mouse buttons.
- `tdd` at the history seam (the pure record of places and position) and rendered input tests that send mouse back and forward.
- `principles` (state-machine-skeleton: one table says which events are history steps).

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 5cbda1c0f0e9ccdd28918cae932bd92ba20fa59a: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- A place is everything needed to show the same screen again: project scope, ticket tab, map or focused epic, selected ticket or question, decision tab, open drawer document. Any change of place by the owner is one step. Scroll, zoom, pan and filters typed mid-way are not steps; they are restored with the place they belong to.
- Back from a focused graph shows the map as it was; forward shows the graph again. Navigating after going back drops the forward steps, as in a browser.
- A sibling build makes Graph open straight on a graph and stop resetting to the map on reselect (docket-dnc.37.24). Do not rely on the reset; reselecting the current tab is not a step.
- Keyboard history keys, if the window has them, follow the same record.


## Scope and boundaries
- Allowed: `crates/docket-window/` and `docs/specs/docket.md`. Protected, do not change: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`. Functions stay under the lint's 100 lines. Commit hooks must pass; never `--no-verify`.
- This is the owner's working desktop and it was overloaded today. Heavy commands run one at a time within your build, with `nice -n 19` and `CARGO_BUILD_JOBS=4`; no parallel test loops, no repeated full suites. Focused tests while working, the full gate once at the end.
- Scratch windows follow AGENTS.md (workspace 15, silent, closed and checked before reporting). Never drive, capture or close the owner's own window. Captures use made-up data only.
- Sibling builds running now, all in `crates/docket-window`: docket-graphfirst (Graph tab opens on a graph: `overview.rs`, `graph/`), docket-history (mouse back and forward: `history.rs`, `navigation.rs`), docket-timeline (Timeline rows: `timeline.rs`, `timeline/`). Keep your changes inside your own area where you can; expect small merges elsewhere.
- The ticket file in this worktree is already the right version; do not copy ticket files from anywhere else.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-7um devserve up`; otherwise use the launch owner docket-history. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-7um/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Done when
- The report has the before and after table of navigation kinds.
- Rendered tests drive mouse back and forward across at least: tab change, project change, map to graph, graph to ticket, and back-then-navigate dropping forward steps.
- `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exits 0.
- A `## Try it` block: a click path for the owner with what back and forward should show at each step.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
