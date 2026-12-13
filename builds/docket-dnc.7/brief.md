# Brief: docket-dnc.7 — window: shell and Dashboard

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-window on feat/docket-dnc.7-window-dashboard. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- Use foreman only for offline ticket and document verbs. Never run its service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.7 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.7/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.7 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.7/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
`docket ui` opens a native window Ryan can use: repo switcher, bottom bar, and a working Dashboard on his real repos that redraws when ticket files change.

## Read first
AGENTS.md (the gate and layer rules: the window crate holds no domain logic); docs/specs/docket.md (decisions 22, 26, 27, the screen states and copy table) and docs/specs/docket.design.md with its mockups; the ticket; branch probe/gpui-window (`git show origin/probe/gpui-window --stat`, then read it: the proven GPUI setup and its findings); mod/main.js and mod/graph.py for the accepted Dashboard prototype (read only); crates/ as merged (docket-core's repository, graph and Herdr seam; docket-fsm and status.rs).

## Tickets
docket-dnc.7. Read it with `foreman show docket-dnc.7` in /home/rpmessner/dev/utils/docket. Do not edit ticket files in this worktree. Report discovered work rather than creating tickets.

## Skills
- `tdd`: the screen and drawer state table tested without a window; a view-model test from fixture repos for each state in the spec's table (loading past 200 ms, no repos configured, a repo fails to read, nothing building, nothing ready, nothing blocked).
- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 6402d759c64930f4f790bf96d6486e0799f00a5f: Standards then Spec, plus Risk (file watching, a polling timer, idle cost). Run the axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Three builds run in parallel on this workspace: docket-dnc.6 (questions on the command line), docket-dnc.7 (window shell and Dashboard), docket-dnc.14 (this repo uses docket for its own tickets). Put each new verb in its own module and file, and keep edits to shared files (the CLI's main.rs, lib.rs, Cargo.toml) to the fewest added lines; do not reformat or reorder what is there. The coordinator merges main into your branch later.
- Lint exceptions: none. Do not touch the lint tables, guard/, scripts/, clippy.toml, deny.toml or rustfmt.toml. If you believe a protected change is needed, ask.
- Dependencies within deny.toml are allowed; no async runtime, database or network client beyond what the spec names.
- State machines are declared with the in-house docket-fsm crate (spec decision 5a); crates/docket-core/src/status.rs is the worked example. If the macro lacks something you need (it has no guards or nested states today), ask before extending it or working around it.
- New tests are Rust tests.
- You are running on a model pi has no catalogue entry for (gpt-6.3-astra). If you see context-limit or truncation trouble, hand off early at a green point and say so.
- Port the logic, leave the prototype's cruft.
- **Ryan tries it early.** As soon as `docket ui` opens a window showing the Dashboard with real data from one repo, even unstyled, commit at a green point and send `hc send t1 "[docket-dnc.7 progress] try it: <exact command> at <short sha>; <what he should see>; <what is not done yet>"`, then carry on. Do the same again when the theme and all states are in. His reactions come back through the coordinator.
- You may launch the window on this desktop to check that it runs and to measure idle CPU and memory, and you must close what you open. Never send key presses or pointer input to the display, and never screenshot the screen. If GPUI can render a view to an image without the display, use that for evidence; otherwise describe what you saw and leave the visual check to Ryan.
- Pixel arithmetic: the lint floor forbids float and lossy casts. Site-level `#[expect(..., reason)]` exceptions are counted against a protected baseline of zero, so the first one you need is a protected change: send the exact sites and reasons to the coordinator as one question, early, rather than discovering them one at a time.
- GPUI and its dependency tree must pass cargo-deny as configured. If a licence or advisory blocks it, send the exact finding; do not edit deny.toml.
- Layout numbers (layers, rows, tracks) come from the core; the window only turns them into pixels. Graph and Questions screens are placeholders in this ticket.
- Herdr state is polled slowly and only while the window is visible; files are watched, not polled.

## Scope and boundaries
crates/docket-window, the `ui` verb in the CLI, Cargo.toml and Cargo.lock, test fixtures. Read real repos only; never write to them. Do not touch mod/.

## Browser checks
None: this work has no web page.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains. A partial report must say partial.

## Done when
Every acceptance box on the ticket holds except Ryan's own check (the coordinator arranges that); `scripts/gate.sh` passes; idle CPU and memory are measured and reported.

## Report back
At the standing-rules report path: what changed, evidence for each acceptance line, review findings per axis (fixed and open), remaining work, commit SHA(s), and final gate output. Say plainly what you could not verify. Include a `## Try it` block: the exact command, what each screen state should look like, and how to trigger the file-change redraw. Then send the report path as specified above.
