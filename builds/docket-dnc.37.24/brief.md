# Brief: docket-dnc.37.24

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-graphfirst on fix/docket-dnc.37.24-graph-opens-on-graph. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-dnc.37.24 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-dnc.37.24 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.24/report.md, not inside this worktree. Then run `hc send t1fx "[docket-dnc.37.24 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.24/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Clicking the Graph tab shows a dependency graph (nodes and edges) straight away. Since docket-dnc.37.8 it opens on the epic tile map in any repo with three or more epics, and the owner could not find his graph: "THERE IS NO GRAPH VIEW ANYMORE, it's just the board all over again"; "you brought it back briefly but clicking on the graph tab again hides it".


## Read first
- `AGENTS.md` and `tickets/docket-dnc.37.24.md` in this worktree.
- `docs/specs/docket.md` decisions 40, 41 and 46 (epic map, focus, shared Board and Graph map state).
- `crates/docket-window/src/overview.rs`, `graph/map.rs`, `board.rs` and wherever a tab click sets the view: find why selecting Graph again returns to tiles.
- The rendered tests for the Graph map and focus from docket-dnc.37.8 and docket-dnc.37.10.


## Tickets
docket-dnc.37.24. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` at the existing state seam (the pure map/focus state the overview table drives): "open Graph in a repo with three or more epics" and "select Graph while a graph is showing" are events with expected states; write them failing first. Rendered tests at 658 and 1198 for what the owner sees.
- `principles` (state-machine-skeleton: the map/focus transitions stay a table); `ui-patterns` for the Epic map button wording.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 9adb8efd5a7836232d91c2254630eb1e0a09f409: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Graph opens on a focused dependency graph: the epic last viewed in that repo, otherwise the first active epic (first in the map's order that is not finished), otherwise the first epic.
- Selecting the Graph tab while a graph is showing changes nothing. It never resets to the tiles.
- The epic map stays one click away behind the existing Epic map button, and coming back from it (Escape or choosing nothing) restores the graph that was showing.
- The Board keeps opening on its map (docket-dnc.37.10): the owner's complaint was about Graph only. This means Board and Graph no longer share "map or focus" on first open; they still share which epic is focused, the filter and scroll. Say in the report exactly what is and is not shared now, so the owner can reverse it.
- The arrow buttons that step between epics stay as they are. Mouse back and forward history is a separate ticket (docket-7um): do not touch history here beyond keeping its tests passing.
- Repos with one or two epics behave as today.


## Scope and boundaries
- Allowed: `crates/docket-window/` and `docs/specs/docket.md`. Protected, do not change: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`. Functions stay under the lint's 100 lines. Commit hooks must pass; never `--no-verify`.
- This is the owner's working desktop and it was overloaded today. Heavy commands run one at a time with `nice -n 19` and `CARGO_BUILD_JOBS=4`; no parallel test loops, no repeated full suites. Run focused tests while working and the full gate once at the end.
- Scratch windows follow AGENTS.md (workspace 15, silent, closed and checked before reporting). Never drive, capture or close the owner's own window. Captures use made-up data only.
- No other build is running. The ticket file in this worktree is already the right version; do not copy ticket files from anywhere else.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-dnc.37.24 devserve up`; otherwise use the launch owner docket-graphfirst. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-dnc.37.24/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Done when
- In a made-up repo with three or more epics, a rendered test shows Graph opening on nodes and edges with no further click, at 658 and 1198.
- A test shows reselecting Graph keeps the graph; a test shows Epic map then back restores the same graph.
- Spec decisions 40, 41 and 46 match the behaviour.
- Before and after captures (made-up data) of the Graph tab's first view, in the build's evidence folder.
- `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exits 0.
- A `## Try it` block: what the owner clicks in his window after install and what he should see.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
