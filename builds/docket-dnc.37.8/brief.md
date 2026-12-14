# Brief: docket-dnc.37.8 — Epic map: a Graph overview of epic tiles with state filters and focus

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-epic-map on feat/docket-dnc.37.8-epic-map. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.37.8 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.8/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.37.8 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.8/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

Never run `hc` with XDG_RUNTIME_DIR changed. Base: 43c2a1b9e92e3e7ab2c5759a5cb776b5b85d49a6 (feat/docket-dnc.37.3-split-desk; you are already on your branch in this worktree). Scratch windows: AGENTS.md, workspace 15, silent, closed and verified before reporting. Never drive or capture Ryan's own window; never read or write his real config or data folders. Scratch repos with separate XDG config, data and runtime folders at literal paths.
- One commit per shell command where lint configuration differs; plain add-then-commit lines are fine. Stage a merge resolution in its own command before committing.
- A safety hook refuses owner actions unless the target is plainly a scratch git repository outside the owner's config. No shell variables or command substitution in paths. For any PTY probe set SHELL=/bin/sh.
- The same hook refuses a shell script that writes a file when it cannot tell the destination. Write files with your file tool, or one literal destination per command.

## Goal
The Graph opens on a map of epic tiles the owner can compare at a glance, filter by state, and focus into one epic's graph at full pane width and back. The ticket (in this worktree; commit it first if it shows as changed) is the scope. Later tickets add cross-epic blocker links (docket-dnc.37.9) and the same map on the Board (docket-dnc.37.10): leave room for them, build neither.

## Read first
AGENTS.md; the ticket; /home/rpmessner/dev/utils/docket/notes/2026-12-13-research-graph-at-scale.md (concept C, "Zoom out to epic tiles, then focus", and its limits); the note on docket-dnc.37 recording the owner's choice of concept C (question docket-q-e3f31238784e0029); /home/rpmessner/dev/utils/docket/builds/docket-dnc.37.7/ (the Mark go controls on the Graph, which this map must carry); docs/specs/docket.md on the Graph and decision 36 (the Decision type: Undecided, Go, Backlog).

## What exists
- `crates/docket-window/src/graph.rs` and `graph/`: the Graph of every epic stacked, with the factory motion and Mark go per epic and for the whole view.
- `crates/docket-core/src/graph.rs`: the data the Graph draws from.

## Decisions already made
- The map is a state of the Graph view, declared in the window's state table as data: Map { filter, scroll } and Focus { epic }, with focus and return keeping the map's filter and scroll. Kept per window across reloads as other view state is.
- Tile groups and filters: Active (something building, ready or with Go), Cross-blocked (its remaining work waits on a ticket in another epic), Idle (open, nothing ready), Finished. Derive the group in one pure function in docket-core, one enum, with a test table; an epic is in exactly one group. Say the precedence you chose when two apply.
- A tile shows name, progress (closed of total), and counts for ready and for Go, using the Decision type's meaning of Go (own or inherited). Finished epics compress to a name and a total. No overlapping or clipped text at 20 epics, at the Split desk ticket pane's width and in the narrow single-pane mode.
- Above the map: the repo-wide ready and undecided count with the existing Mark N go control and its confirm and undo, unchanged in behaviour.
- Clicking a tile focuses that epic's graph at full pane width with an "Epic map" control to return. Keyboard: tiles reachable and openable; Escape or the control returns.
- A repo with one or two epics opens directly on the graph it shows today, with the Epic map control available; say exactly what it shows.
- Motion: the factory motion stays, on active epics' tiles only at map level; nothing else animates on the map.
- The control interface (`docket ui send`, `ui state`) reports map or focus, the filter and the focused epic, and can set them.
- Three sibling builds are changing the window at the same time (Pull requests moving into the decision pane; a Stalled group on the Go tab and status line; coordinator states on the status line). Stay inside the Graph; keep edits to shared view code small and expect a merge.
- Protected, do not change: lint tables, guard/, scripts/, clippy.toml, deny.toml, rustfmt.toml, crates/docket-platform/tests/boundary.rs.
- Theme colours only; product text says owner. Spec decision (use number 41; the coordinator renumbers at integration if needed) and README.

## Skills
principles (state-machine-skeleton); tdd for the group function and the map and focus transitions; ux-laws and ui-patterns for the tiles; ux-critique on captures; verify-before-claiming; code-review against the base: Standards, Spec.

## Done when
Every acceptance box holds with evidence; rendered tests with real clicks cover: 20 epics on the map, each filter, focus and return with filter and scroll kept, Mark N go from the map, one-epic and two-epic repos, narrow mode; captures with made-up data (20 epics, 2 epics) at 658 and 1198 logical pixels and at narrow, before and after; `scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path (later rounds report-r2.md and so on): the state table, the group function's table, captures, tests, commit SHAs, gate tail, critique findings fixed or open, what docket-dnc.37.9 and docket-dnc.37.10 can build on, a Try it block. Then send the path.
