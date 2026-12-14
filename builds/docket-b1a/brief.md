# Brief: docket-b1a

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-finishedepic on feat/docket-b1a-finished-epics. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-b1a --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-b1a question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-b1a/report.md, not inside this worktree. Then run `hc send t1fx "[docket-b1a report] /home/rpmessner/dev/utils/docket/builds/docket-b1a/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
An epic whose work is all finished says so. Owner, 2026-12-14: "is docket-dnc.37 building? ... why does it not show as complete then? do we have a gap in process that allowed this to happen?" The epic was open and approved with all 28 children closed. The window showed approved work with nothing building; `docket check` was clean; nothing told anyone to close it.


## Read first
- `AGENTS.md`; `tickets/docket-b1a.md` and `tickets/docket-akf.md` in this worktree.
- `crates/docket-core`: `check`, the graph and dashboard code that computes epic progress (`graph/dashboard.rs`), `close`. `crates/docket-window`: Board and its progress bar, Graph epic tiles, the Go tab.
- `docs/specs/docket.md` on epics, the epic map, progress, and check warnings; `docs/coordinator.md` close-out.


## Tickets
docket-b1a. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` at the core seam: a derived fact "finished epic" (open epic, at least one child, no open child at any depth) tested as a table, including a new epic with no children (not finished), an epic whose only open child is itself a finished epic, and Backlog children (not finished: parked work is still work).
- Rendered tests at 658 and 1198. `ui-patterns` for the wording.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 9d4d3e0e4c5545cfc102b95350955d682f2bbca2: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Finished is derived, not stored: no file format change.
- `docket check` in the main checkout warns "epic X: all N tickets are closed; close it or add work".
- The window shows a finished epic as Finished, waiting to be closed, with its count and one owner action that closes it (confirm in place, with Undo like other closes), in Board, Graph and the Go tab. It is never shown as Ready or as approved work with nothing building.
- Closing a ticket through `docket close` says so when it was the last open child of its epic, in the command output.
- `docs/coordinator.md` close-out gains a step: after closing a ticket, if its parent now has no open children, the coordinator proposes closing the epic to the owner in the same turn (with the README update the house rule requires at an epic close), or files the remaining work.
- The Board's progress bar: an outside design review found it draws the ready/blocked mix beside a label that says "N of M done", so a solid green bar sits next to "0 of 27 done". Make the bar's fill equal the done fraction, since a finished epic must look finished and an unstarted one must not. Keep it to that.
- Agents may not close an epic on their own judgement through this new action; the window action is the owner's. `docket close` for agents is unchanged.


## Scope and boundaries
- Allowed: `crates/docket-core/`, `crates/docket-cli/`, `crates/docket-window/`, `docs/specs/docket.md`, `docs/coordinator.md`, `README.md`. Protected, do not change: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`. Functions stay under the lint's 100 lines.
- Tests use scratch repos at literal paths; never the real user config, this clone's stores or other repos.
- This is the owner's working desktop and five builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`; focused tests while working, the full gate once at the end. No ticket label on scratch terminals. Scratch windows per AGENTS.md (workspace 15, silent, closed and checked). Never drive, capture or close the owner's own window. Captures use made-up data.
- Sibling builds now running in the same crates: docket-s2p (new tickets lead the Go tab), docket-fow (work waiting on the owner's trial; hold kinds in `stalled`), docket-cl2 (build-terminal kinds in `stalled`), docket-4bo.14 (remote answers). Keep your change to your own section and helper module; merge `origin/feat/docket-dnc.37.3-split-desk` before your final gate. Ask me if a sibling's merged change collides.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket. Note: this repo's own `tickets/docket-dnc.37.md` is a real finished epic; your check warning will fire on it in this worktree and that is expected. Do not close it.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-b1a devserve up`; otherwise use the launch owner docket-finishedepic. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-b1a/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Done when
- The finished-epic table is tested; `check` warns for it and not for a childless epic.
- Rendered tests and before and after captures (made-up data) of a finished epic in Board, Graph and the Go tab at both widths, and of the corrected progress bar at 0, partial and all done.
- `docket close` output tested for the last child.
- Spec, `docs/coordinator.md` and README updated.
- `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exits 0.
- A `## Try it` block for the owner.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
