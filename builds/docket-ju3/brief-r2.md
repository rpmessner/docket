# Brief: docket-ju3

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-backlogrefusals on feat/docket-ju3-backlog-refusals. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-ju3`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-ju3 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-ju3 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under /home/rpmessner/dev/utils/docket/builds/docket-ju3/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-ju3 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-ju3/report-r2.md, not inside this worktree. Then run `hc send t1fx "[docket-ju3 report] /home/rpmessner/dev/utils/docket/builds/docket-ju3/report-r2.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Build the owner's pick for docket-ju3, "Notice": on Backlog, a parked ticket he cannot approve yet shows a tinted notice above its buttons ("Not approved · Proposal incomplete", the reason in a sentence, and whether the coordinator has been told), with Approve and Use epic approval locked; buttons that cannot apply are not offered. He clicked both on a parked epic and said "the buttons don't seem to do anything": the refusal was an unstyled line listing markdown headings.


## Read first
- `AGENTS.md`; the ticket: `docket show docket-ju3` in the main checkout (`/home/rpmessner/dev/utils/docket`).
- The approved pictures: `docket question show docket-q-ba9addb2433e594c --json` there, option "Notice", changes before-658, before-1198, refused-658, refused-1198. Open every one; your built screens are compared with them at close-out.
- `crates/docket-window/src/backlog.rs` (`backlog_view`, `backlog_rows`, `park_message`, `row_button`, the triage machine), `crates/docket-core/src/work_approval.rs` (`check`, `incomplete`, gap wording), `crates/docket-core/src/backlog.rs`, `crates/docket-core/src/repository/write/decision.rs` (`park_unmarked`, `reconcile`), how Work approvals shows a ticket that is not ready (`crates/docket-window/src/go/`), and how owner actions notify the coordinator (wake/notice routing).
- This worktree starts on the Herdr look branch (pull request 182) at its current head, which contains the integration branch.


## Tickets
docket-ju3. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- State first: extend the Backlog row machine (idle, locked with reason, asked, writing, done with Undo, failed); no ad-hoc flags.
- `tdd` at these seams:
  - core: a parked ticket's approvability and its owner-facing reason (never heading names in the sentence shown to him; the exact gaps may appear as secondary detail); "Use epic approval" is available only for a non-epic ticket whose epic is approved; `park_unmarked` leaves an epic that still has open or in-progress children where it is, and still parks one whose children are all closed or parked.
  - notice: clicking a locked approve button records and delivers one notice to the ticket's coordinator naming the ticket and what is missing; repeated clicks do not repeat it; the row then says the coordinator has been told. With no coordinator reachable the row says that instead of claiming delivery.
  - window, headless at 658 and 1198: a complete row (all buttons work, Approve gives the Approved line with Undo), an incomplete row before and after the click, an epic row (no Use epic approval), a ticket whose epic is not approved (no Use epic approval), keyboard reachability, two projects.
- `verify-before-claiming` before the report; `ux-critique` on your own captures.
- Evidence: rendered before and after captures for the same four change names as the approved pictures, made-up data with at least eight parked tickets across two projects and long titles and reasons; one folder per change under `builds/docket-ju3/evidence/`.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 56ab4fdec0c7372bafa587dc414efdf20842f206: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- The rule stays: no approval without a complete proposal. Only the owner approves or parks, from the window.
- Wording for him: "This ticket was written before proposals were required. Its coordinator must complete the proposal before you can approve it." when sections are missing; a matching plain sentence for the other gaps (duplicate, out of order, Visual change not Yes or No, design label disagreeing).
- A read-only way for agents to ask whether a ticket's proposal is complete is wanted (another coordinator asked for it): add it to `docket show --json` as a field, not a new verb, and list it in the report under "For skills".


## Scope and boundaries
- Allowed: `crates/docket-window/src/backlog*`, the core backlog, work approval and decision write paths and their tests, the notice routing needed for the coordinator message, `docket show` JSON, fixtures, `docs/specs/docket.md` and the command catalog/help.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files. The question machine and merge-approval rules are out of scope.
- This is the owner's working desktop and other builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`. No ticket label on scratch terminals. Never drive, capture or close the owner's own window; captures are offscreen with made-up data only. Never use an owner flag against the real store.
- Do not create, copy or edit ticket files. No push, no pull request, no ticket close.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-ju3 devserve up`; otherwise use the launch owner docket-backlogrefusals. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-ju3/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
docket-ju3 docket-q-ba9addb2433e594c 01ffc4f6980f8bf1125e488dcc29eab0e7981a38209a1da594ca45242e6cd08a Notice


## Done when
- Backlog matches the approved Notice pictures at 658 and 1198, the tests above pass, and `scripts/gate.sh` exits 0.
- The report has Try it, the evidence table, "For skills" and what was not verified.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
