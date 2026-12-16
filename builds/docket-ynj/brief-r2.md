# Brief: docket-ynj

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-proposal on feat/docket-ynj-expand-proposal. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-ynj`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then only the gates named under Done when for paths you touched. Builds never run the Python 3.9 check. Publish runs every gate.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-ynj --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-ynj question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-ynj/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-ynj images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-ynj/report-r2.md, not inside this worktree. Then run `hc send t1fx "[docket-ynj report] ~/dev/utils/docket/builds/docket-ynj/report-r2.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Build the owner's pick for new tickets in Work approvals: Expand. Rows under "Needs your decision" stay as short as today, with a chevron that opens the ticket's whole proposal in place, so the owner can read what he is approving without leaving the list.


## Read first
- `AGENTS.md`; `docket show docket-ynj` (with the round's measurements in its note) and the answered question `docket question show docket-q-026ec45749848dde` in the main checkout `~/dev/utils/docket`. The round's report is `builds/docket-ynj/report.md` there; its branch is gone, write the code fresh.
- The pictures on the `pr-assets` branch at commit e68d0f1: `docket-ynj/new-rows-658/expand.png`, `new-rows-1198/expand.png`, `new-open-658/expand.png`, `new-open-1198/expand.png`.
- Work approvals in `crates/docket-window/src/go/view.rs`, `go/new.rs`, `go/view/awaiting.rs`; the ticket reader `go/reader.rs` for how a proposal's headings are drawn; the Inbox reader's quote style in `view/messages/reader.rs`; the `row_reflow` test table from pull request 251. The ticket form after pull request 259 (three headings for bugs and chores, seven otherwise, Visual change may be Specified with a quote). Base tip is 078c0b9.
- The `tdd` and `verify-before-claiming` skills.


## Tickets
docket-ynj. The coordinator has claimed the tickets. Do not change ticket status.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- Window tests first, failing on the base: a complete new row has a chevron; activating it (pointer, and Enter or Space by keyboard) opens the whole proposal in place with each heading the ticket has, in form order; activating it again closes it; Approve and Keep in Backlog are available collapsed and expanded and their bounds are identical in both states (the round measured (424,234) and (510,234) at 658 and (970,242) and (1056,242) at 1198; assert no movement, not those numbers); rows below move down and nothing above moves.
- Only one row is open at a time unless the round's pictures show otherwise; say which you built. The open row survives a project re-read (the window re-reads continually; a re-read must not close it, as the Graph menu fix in pull request 249 established) and closes when its ticket is approved, kept, or leaves the list. Scroll position holds when a row opens.
- A Specified look shows the owner's quote in the Inbox reader's quote style. A bug with three headings shows three; no empty headings.
- An incomplete new ticket keeps today's behaviour (its missing answers named, Approve withheld); do not regress the refusal reason from pull request 259.
- Add the new rows, collapsed and expanded, to the `row_reflow` table at 658 and 1198; Tab order is title, chevron, Approve, Keep in Backlog.
- No change to approval rules, to what makes a proposal complete, or to the ticket reader.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 078c0b9d06777834e609e2422277984aae1012da: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Expand, as pictured. Not Summary, not Side.
- Rows at rest are the same height as today.


## Scope and boundaries
- Allowed: Work approvals' new-ticket rows and their tests; an additive change in `kit.rs` only if needed, and tell me first.
- Nothing else is building in this repo right now.
- After merging the tip, check for helpers left without callers and needless `crate::kit::` qualifications; warnings are denied.
- Never push, open a pull request, close a ticket, or touch the owner's live window or records. Made-up data and scratch stores only; never use the owner flag against the real store. Do not use broad `git restore` or `git checkout` of paths; if a guard blocks a command, ask me, never retry in another shape. Do not copy ticket files into the worktree.
- Questions to me as `[docket-ynj question] ...` with `hc send t1fx`.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-ynj devserve up`; otherwise use the launch owner docket-proposal. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-ynj/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
docket-ynj docket-q-026ec45749848dde a4e9a12c9c00e0f6f13af1d382e2ae4203b2c97c8a25440792bab9c194adad70 Expand


## Done when
- `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=3 nice -n 19 scripts/gate.sh` exits 0 after merging `origin/feat/docket-dnc.37.3-split-desk`, the worktree is clean and committed, before and after captures through `Request::Shot` with the same realistic made-up morning as the mockups are saved in the main checkout under `builds/docket-ynj/evidence/` as `new-rows-658-before.png`, `new-rows-658-after.png` and likewise for `new-rows-1198`, `new-open-658` and `new-open-1198` (eight files, distinct names), with a `manifest.json` beside them of the form `[{"change":"docket-ynj/new-rows-658","before":"new-rows-658-before.png","after":"new-rows-658-after.png"}, ...]`, and the report (what changed, the tests, anything different from the picture, review, Not verified, a Try it for the owner; for a change this size the report may be short) is sent as `[docket-ynj report] PATH`.

## Report back
Write one file at the standing-rules report path:
- Coordinator marked this brief `Small` under Done when: use the `pr` skill’s format only (Summary, Evidence, Merge Danger), then append `## Review notes` with findings per axis and anything unverified. The coordinator creates `pr.md`.
- Otherwise: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output.

For either format, include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
