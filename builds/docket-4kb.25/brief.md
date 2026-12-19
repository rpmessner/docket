# Brief: docket-4kb.25

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-timelinetab on fix/docket-4kb.25-timeline-tab. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-4kb.25`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-4kb.25 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-4kb.25 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-4kb.25/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-4kb.25 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-4kb.25/report.md, not inside this worktree. Then run `hc send t1fx "[docket-4kb.25 report] ~/dev/utils/docket/builds/docket-4kb.25/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
In the wide window, pressing Tab on a freshly opened Timeline reaches a row and shows its three actions (Still wanted, Move to Backlog, Close as stale), as it already does in the narrow window and with the pointer.


## Read first
- `AGENTS.md`; the ticket (`docket show docket-4kb.25` in the main checkout `~/dev/utils/docket`).
- The `diagnosing-bugs` skill (reproduce first), `tdd`, `verify-before-claiming`.
- The Timeline view and its triage focus in `crates/docket-window/src` (search `triage.focus` and `prepare_divider`), and the row actions merged in pull request 247. Base tip is 289473d.


## Tickets
docket-4kb.25. Start with `docket update <id> --status in_progress` for each unclaimed ticket in ~/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- A lead from the hover fix build (docket-4kb.24), not a conclusion: opened fresh in the split layout, the Timeline's `triage.focus` is never initialised because `prepare_divider` takes the fallback focus first, so Tab does not reveal the row actions. Prove it before fixing.
- Reproduce first: a window test at 1198 that opens the Timeline as the first thing, presses Tab and expects the first row focused with its actions visible. It must fail on 289473d. Tell me if you cannot reproduce it.
- Fix at the cause. Then tests: at 1198, Tab reaches the first row, then each action in order, then the next row; the same at 658 still passes; entering the Timeline from another tab, and after resizing narrow to wide, behave the same; the divider is still reachable and movable by keyboard.
- Check whether another tab in the split layout has the same fault (Board, List, Backlog, Graph opened fresh at 1198). Fix it only if it is the same cause in the same place; otherwise report it and leave it.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 289473d5d06b29f04be24cf1aa9b6b5695aa513b: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- The Design line below is the launcher's fixed form: no control or layout changes, only where keyboard focus starts.
- The row actions and the divider keep their look and behaviour.


## Scope and boundaries
- Allowed: focus set-up for the Timeline and the split layout; tests.
- Running beside you or waiting to merge: the hover fix (docket-4kb.24, `number.rs`), the stalled count (docket-4kb.22), the picture-queue test fix (docket-hlp, `pulls/images/queue.rs`), the Inbox (docket-y88, a new Decisions tab). Stay out of their files; tell me before changing `kit.rs` beyond an additive fix.
- After merging the tip, check for helpers left without callers and needless `crate::kit::` qualifications; warnings are denied.
- Never push, open a pull request, close a ticket, or touch the owner's live window or records. Made-up data only. Do not use broad `git restore` or `git checkout` of paths; if a guard blocks a command, ask me, never retry in another shape. Do not copy ticket files into the worktree.
- Questions to me as `[docket-4kb.25 question] ...` with `hc send t1fx`.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-4kb.25 devserve up`; otherwise use the launch owner docket-timelinetab. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-4kb.25/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 scripts/gate.sh` exits 0 after merging `origin/feat/docket-dnc.37.3-split-desk`, the worktree is clean and committed, and the report (the proven cause, the failing test before the fix, the fix, what other tabs you checked, review, Not verified, a Try it for the owner) is sent as `[docket-4kb.25 report] PATH`.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
