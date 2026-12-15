# Brief: docket-2nt

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-approvedwork on feat/docket-2nt-approved-work. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-2nt`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-2nt --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-2nt question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under /home/rpmessner/dev/utils/docket/builds/docket-2nt/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-2nt images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-2nt/report-r2.md, not inside this worktree. Then run `hc send t1fx "[docket-2nt report] /home/rpmessner/dev/utils/docket/builds/docket-2nt/report-r2.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Build the owner's pick for docket-2nt, "Below the queue": on Work approvals, under what waits for approval, a collapsible "Approved" section lists approved work with its state and two controls, Remove Go and Move to Backlog, so he can take back a Go or park approved work at any time. Today neither is possible once he leaves the page; he said "i can't see where i'm able to do this on that page".


## Read first
- `AGENTS.md`; `tickets/docket-2nt.md`.
- The approved pictures: `docket question show docket-q-860947a7fe5a9ed0 --json` in the main checkout (`/home/rpmessner/dev/utils/docket`), option "Below the queue", changes queue658, queue1198, approved658, approved1198, undo658, undo1198, studio658, studio1198. Open every one; your built screens are compared with them at close-out.
- `crates/docket-window/src/go/` (`view.rs` `go_row`, `go_undo`, the decision machine), `backlog.rs` (`park_button`, triage writes and receipts), `crates/docket-core/src/repository/write/decision.rs` and the triage/receipt code it uses, `docs/specs/docket.md` on Go, Backlog and Undo.
- This worktree starts on the reworked Herdr look branch (pull request 182), which already contains the integration branch. An unmerged change adds tinted callouts to Work approvals rows (pull request 186, local branch `feat/docket-2jf-design-dispatch`); read its `go/` changes and keep yours easy to merge with them, do not merge it.


## Tickets
docket-2nt. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- State first: this is owner-action state (idle, confirming or writing, done with Undo, failed, locked while building). Extend the existing decision machine table; no ad-hoc flags.
- `tdd` at these seams: core, removing a Go from an approved, not started ticket and parking it, each with a receipt and Undo that restores exactly the prior state, and refusal while a build is running or after a later change (Undo must not overwrite a newer approval); window headless tests for the section (collapsed and open, count, states Ready, Building, Held, Waiting on you, the design callout row), locked controls with "Both actions are locked during a build.", the confirmation line with Undo, keyboard reachability, two projects, 658 and 1198.
- `verify-before-claiming` before the report; `ux-critique` on your own captures.
- Evidence: rendered before and after captures for the same eight change names as the approved pictures, made-up data with at least ten tickets across two projects and long titles; one folder per change under `builds/docket-2nt/evidence/`.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 74467a67e0c00092571820170fa5e148ebab8a18: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Only the owner, from the window, can remove a Go or park approved work. No new agent command, no command line path for agents.
- The coordinator is notified of each (the same route as other owner actions) so a held or queued build is not launched afterwards.
- Whether the section starts collapsed is remembered per project for the session; default open.


## Scope and boundaries
- Allowed: `crates/docket-window/src/go/`, `backlog.rs` where the park control is shared, the core decision/triage write path and its tests, fixtures, `docs/specs/docket.md`.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files. The merge-approval rules and question machine are out of scope.
- This is the owner's working desktop and other builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`. No ticket label on scratch terminals. Never drive, capture or close the owner's own window; captures are offscreen with made-up data only. Never use an owner flag against the real store.
- Do not create, copy or edit ticket files. No push, no pull request, no ticket close.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-2nt devserve up`; otherwise use the launch owner docket-approvedwork. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-2nt/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
docket-2nt docket-q-860947a7fe5a9ed0 a184d608b1ed6b6604f05356e8d88ee54e2b625f662119254f7a72abd2765b27 Below the queue


## Done when
- Work approvals matches the approved pictures at 658 and 1198, both actions work with Undo on a disposable store, building tickets are locked with the reason, the tests above pass, and `scripts/gate.sh` exits 0.
- The report has Try it, the evidence table and what was not verified.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
