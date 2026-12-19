# Brief: docket-4kb.3

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-breadcrumb on feat/docket-4kb.3-graph-breadcrumb. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-4kb.3`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-4kb.3 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-4kb.3 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-4kb.3/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-4kb.3 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-4kb.3/report-r2.md, not inside this worktree. Then run `hc send t1fx "[docket-4kb.3 report] ~/dev/utils/docket/builds/docket-4kb.3/report-r2.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Build the owner's pick, **Breadcrumb**, for the Graph's control row: "Epic map" as a link followed by the epic's name like a path; the Building, Ready and Blocked counts as coloured chips; back and forward arrows around an "N of M" control that is a menu listing the epics to jump straight to one; zoom out, fit with the percentage (resets the view), zoom in as icon buttons. The owner: "the graph could use a redesign for the controls at the top".


## Read first
- `AGENTS.md`; the ticket (`docket show docket-4kb.3` in the main checkout `~/dev/utils/docket`); the round's report `builds/docket-4kb.3/report.md` (what the prototype did and found; the prototype branch is gone, build it properly).
- The Graph's top row in `crates/docket-window/src/graph.rs` and neighbours, in every state (on the map, in one epic, first or last epic, a single epic, a 160-character name); `kit.rs`; the picked pictures `~/dev/utils/docket-assets/docket-4kb.3/graph-658/breadcrumb-658.png` and `graph-1198/breadcrumb-1198.png`.
- The dispatch skill's `closeout.md` on design builds (evidence folders, captures).


## Tickets
docket-4kb.3. Start with `docket update <id> --status in_progress` for each unclaimed ticket in ~/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- The jump menu was only drawn closed in the mockup: build it for real with the kit's menu. It lists the epics of the category the arrows walk (same iterator as the counter, as merged in docket-4kb.6), marks the current one, shows each epic's number, name and state counts, is fully keyboard operable (open, arrows, Enter, Escape returns focus to the trigger), and scrolls when long. Tests first: choosing an entry lands on that epic; the counter, arrows and menu always agree; one epic only disables the arrows and the menu says so.
- Zoom in and zoom out are new controls over the existing zoom: same steps and limits as the wheel, disabled at the limits; the percentage with the fit icon resets the view (tooltip "Reset view"). Test each against the wheel's result.
- Bundle the Lucide icons used (zoom-in, zoom-out, scan) with the others; every icon-only control has a tooltip and an accessible name.
- One line at 658 with a 160-character epic name: the name takes the remaining width and ends in an ellipsis, never mid-control; its tooltip has the full name. Add the open menu as a local capture and inspect it; the two evidence changes show it closed, as picked.
- Evidence for the pull request: whole-window offscreen captures before and after, same made-up data, one folder per change in `builds/docket-4kb.3/evidence/<change>/{before,after}.png` (main checkout), change names exactly: `graph-658`, `graph-1198`. Compare your after pictures with the picked ones and list every visible difference in the report.
- A measuring test at the narrowest pane, 658 and 1198 with 160-character titles and the longest ticket number (`docket-dnc.37.17`): no text crosses its row or container, enters a neighbouring column, or is cut without an ellipsis in its own cell.
- Run `ux-critique` on the captures; `verify-before-claiming`; `code-review` (Standards, Spec, Risk).

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 3bc6d6b97ec2b226d39d84adce152c8cbb89ff7c: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Option picked: Breadcrumb (docket-q-c169419d4a161454), against the round's recommendation of Toolbar.
- The graph itself is unchanged: nodes, edges, layout, pan and wheel zoom, the moving dots on edges of building tickets, the legend and the "All epics · Approve N" control under the row.
- Use the Rail kit (`crates/docket-window/src/kit.rs`, merged) for any control you touch.
- If the picked picture and a rule in core disagree, stop and ask me.


## Scope and boundaries
- Allowed: the Graph's control row in `crates/docket-window/src/graph.rs` and its neighbours, icon assets, their tests.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files.
- This is the owner's working desktop and several other builds are running. Heavy commands one at a time, `nice -n 19`, `CARGO_BUILD_JOBS=2`, `RUST_TEST_THREADS=2`. No ticket label on scratch terminals. Never drive, capture or close the owner's own window; captures are offscreen with made-up data only.
- Running now: panels (docket-4kb.12, t259: window frame and every pane's width budget), the reader (docket-4kb.11), approval buttons (docket-4kb.13: `kit.rs` busy state), Work approvals (docket-4kb.10: receipts; it left the Undo in `graph/batch.rs` alone, and so do you). You own the Graph's top control row only. Tell me before touching `kit.rs` beyond adding icons, or a shared width helper.
- Do not create, copy or edit ticket files. No push, no pull request, no ticket close. Questions to me with `hc send`.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-4kb.3 devserve up`; otherwise use the launch owner docket-breadcrumb. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-4kb.3/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
docket-4kb.3 docket-q-c169419d4a161454 96a38415aa2a6cd01fd0a6dd8887a6d83bc7f8f2d1aa955d96682255dbbf7cf4 Breadcrumb


## Done when
- `scripts/gate.sh` exits 0 after merging `origin/feat/docket-dnc.37.3-split-desk`, the worktree is clean and committed, evidence is in place, and the report (what changed, differences from the pick, review, Not verified, a Try it for the owner) is sent as `[docket-4kb.3 report] PATH`.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
