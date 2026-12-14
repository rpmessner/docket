# Brief: docket-s2p

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-newdecisions on feat/docket-s2p-new-needs-decision. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-s2p --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-s2p question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-s2p/report.md, not inside this worktree. Then run `hc send t1fx "[docket-s2p report] /home/rpmessner/dev/utils/docket/builds/docket-s2p/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
A ticket that needs the owner's decision shows up where he decides, with a button. Today it cannot. Owner, 2026-12-14: "if you filed a ticket why don't I see anything in go", then "but there's nothing IN THE GO TAB", and on being sent an owner step to approve an epic: "if you want me to approve something, isn't that a question, not a step for me?". Since docket-dnc.45 a new ticket without an approved epic starts in Backlog; the Go tab lists approved work only and its badge can never light for a new ticket. He had to paste a command into a terminal to approve the epic this ticket belongs to. This is the most basic interaction the window has: get it right.


## Read first
- `AGENTS.md`; `tickets/docket-s2p.md` (body and its dated note) and `tickets/docket-akf.md` in this worktree.
- `docs/specs/docket.md`: the Go decisions (31, 33, 36, 39 as rewritten by docket-dnc.45), Backlog and triage (34), the top bar counts (44).
- `crates/docket-window/src/go.rs`, `backlog.rs`, the badge counting for tabs and projects, and `crates/docket-core/src/repository/write/decision.rs` (the decision table).
- `README.md` sections on Go and Backlog.


## Tickets
docket-s2p. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` at the core seam first: which Backlog tickets are "new" (never decided by the owner) and which he parked or kept; then rendered tests of the Go tab and badges at 658 and 1198.
- `principles` → state-machine-skeleton: extend the existing decision table; do not add a parallel mechanism. `ui-patterns` and `ux-laws` for the row and its two actions. `codebase-design` for where "new" is recorded.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 9d4d3e0e4c5545cfc102b95350955d682f2bbca2: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- No third state returns. A new ticket is still in Backlog for every other purpose: not buildable, not in the queue, `ready --unmarked` stays empty.
- Inside Backlog, tell apart "new, never decided" from "decided: the owner parked it or chose to keep it there". Record the owner's decision as an owner record (the shared store in Git's common directory is where Go marks live); a ticket with no such record and no approval is new. Existing Backlog tickets with a dated docket park note written because the owner removed approval or parked them count as decided; tickets agents filed straight into Backlog count as new. State exactly how you tell, and test it.
- The Go tab leads with a section for new tickets: title, id, type, the first line of why, and two buttons that act directly: approve (the existing Mark go effect, reopening as needed) and keep in Backlog (records the decision; the ticket leaves the section and stays in the Backlog tab). An epic shows how many tickets it carries. Clicking the title reads the ticket beside it. Undo as the existing approvals have.
- The Go tab badge and each project's badge count new tickets. The Backlog tab shows decided tickets; new ones may appear there too only if clearly marked, but the Go tab is where they are decided.
- A notice goes out when new tickets arrive, as for questions (the `[docket] ...` lines coordinators and the owner already get). Keep it to one line per batch.
- Agents get no new power: they file tickets as today and cannot approve or record the keep decision.
- Wording: keep the tab called Go in this ticket (renaming is a separate owner decision). The section heading and buttons use plain words; propose them in the report with the captures.


## Scope and boundaries
- Allowed: `crates/docket-core/`, `crates/docket-cli/`, `crates/docket-window/`, `docs/specs/docket.md`, `README.md`. Protected, do not change: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`. Functions stay under the lint's 100 lines.
- Tests use scratch repos at literal paths and never the real user config, this clone's stores, or other repos' tickets.
- This is the owner's working desktop and five builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`; focused tests while working, the full gate once at the end. No ticket label on scratch terminals. Scratch windows per AGENTS.md (workspace 15, silent, closed and checked). Never drive, capture or close the owner's own window. Captures use made-up data.
- Sibling builds now running in the same crates: docket-fow (a state for built work waiting on the owner's trial; aged holds in `stalled`), docket-cl2 (`stalled` and pickup for a build whose turn ended), docket-b1a (finished epics in check, Board, Graph and Go tab), docket-4bo.14 (remote answers; `crates/docket-window/src/machines/`). You all touch the Go tab: keep your change to your own section and helper module, and merge `origin/feat/docket-dnc.37.3-split-desk` before your final gate. Ask me if a sibling's merged change collides.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket. The ticket files in this worktree are the right versions.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-s2p devserve up`; otherwise use the launch owner docket-newdecisions. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-s2p/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Done when
- In a scratch repo: an agent files a ticket with no approved epic; it appears in the Go tab's new section and counts in the badges; approve makes it Go and buildable; keep in Backlog removes it from the section and it stays in Backlog as decided. Tested at the core seam and rendered at both widths.
- Upgrade case tested: existing agent-filed Backlog tickets show as new; owner-parked ones do not.
- The notice is tested.
- Before and after captures of the Go tab and the top bar badge at both widths (made-up data).
- Spec decision added or amended; README updated.
- `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exits 0.
- A `## Try it` block: what the owner should see on the Go tab for this repo's own waiting tickets after install.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
