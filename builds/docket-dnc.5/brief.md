# Brief: docket-dnc.5 — graph data: graph --json with layout and routing in the core

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-graph on feat/docket-dnc.5-graph-data. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- Use foreman only for offline ticket and document verbs. Never run its service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.5 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.5/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.5 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.5/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
`docket graph --json [<epic>]` gives the window everything it draws: per epic, nodes with state, layer, row, unlock count and documents, and edges with waypoints, laid out by code in the core.

## Read first
AGENTS.md (the gate and layer rules); docs/specs/docket.md and docs/specs/docket.design.md; the ticket; crates/ as merged (docket-dnc.2 built the ticket model, YAML reader, hand-written canonical printer, repository discovery and the read verbs: build on them, do not duplicate them). Spec decisions 11, 12, 23, 24 and acceptance check 4. mod/graph.py and the `graph()` routing in mod/main.js are the accepted reference behaviour to port (read them; do not edit them). `hc ls --help`, `hc get --help` for reading Herdr terminals and their labels.

## Tickets
docket-dnc.5. Read it, including its Notes, with `foreman show docket-dnc.5` run in /home/rpmessner/dev/utils/docket (the main checkout has the latest notes). Do not edit ticket files in this worktree; the coordinator closes the ticket after verification. Report discovered work rather than creating tickets.

## Skills
- `tdd`: core property tests for the layout invariants (no edge crosses a card; all edges into one ticket share a track and no two bundles share one; long edges pass through reserved empty slots); command-line tests for the JSON shape and for the Herdr-absent fallback.
- `verify-before-claiming` before writing the report.
- `code-review` on your diff against a68cecf910afca1ca3ea192a0d9fe86ec29d78c4: Standards then Spec (the ticket), plus Risk (the JSON contract the window depends on and the call out to an external program). Run the axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Two other builds are running in parallel on this workspace (docket-dnc.3 write verbs, docket-dnc.4 documents and check, docket-dnc.5 graph data). To keep merges clean: put each new verb in its own module and file, and keep your edits to shared files (the CLI's main.rs dispatch, lib.rs, Cargo.toml) to the fewest added lines possible; do not reformat or reorder what is there. Expect the coordinator to merge main into your branch later.
- Lint exceptions: none. Do not touch the lint tables, guard/, scripts/, clippy.toml, deny.toml or rustfmt.toml. If you believe a protected change is needed, ask.
- Dependencies within deny.toml are allowed; no async runtime, database or network client.
- New tests are Rust tests, not Python scripts, unless a test must drive an external program in a way Rust cannot reasonably do; say why if so.
- You are running on a model pi has no catalogue entry for (gpt-6.3-astra). If you see context-limit or truncation trouble, hand off early at a green point and say so.
- Layout method: longest-path layering, a virtual waypoint in every layer a long edge crosses (one chain per source), repeated barycenter sweeps keeping the pass with the fewest crossings, then per-gutter track ordering. No layout library.
- Node state: closed, building, ready, blocked. `building` means a live Herdr terminal carries the label `ticket=<id>`; `hc ls` does not print labels, so filter with `hc ls --label ticket=<id>` or read `hc get`. If hc is missing, not running, slow or errors, fall back to ticket status in_progress; docket never fails because Herdr is absent. Put the Herdr read behind a small seam so tests supply a fake.
- Pixel positions are the window's job: the core gives layers, rows, tracks and waypoints as integers. No float maths is expected here.
- Port the logic, leave the prototype's cruft.

## Scope and boundaries
crates/, Cargo.lock, test fixtures. Never write to another repo's tickets or documents; use fixture repos in temporary directories for anything that writes. Do not touch mod/ (the live Herdr view reads it).

## Browser checks
None: this work has no web page.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains. A partial report must say partial.

## Done when
Every acceptance box on the ticket holds; `scripts/gate.sh` passes; the graph for the dotfiles and skills epics is produced and its node states and edges agree with mod/graph.py's output for the same repos (report any intended difference).

## Report back
At the standing-rules report path: what changed, evidence for each acceptance line, review findings per axis (fixed and open), remaining work, commit SHA(s), and final gate output. Say plainly what you could not verify. Then send the report path as specified above.
