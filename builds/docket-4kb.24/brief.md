# Brief: docket-4kb.24

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-hoverreflow on fix/docket-4kb.24-hover-reflow. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-4kb.24`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-4kb.24 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-4kb.24 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-4kb.24/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-4kb.24 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-4kb.24/report.md, not inside this worktree. Then run `hc send t1fx "[docket-4kb.24 report] ~/dev/utils/docket/builds/docket-4kb.24/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Stop rows changing size when the pointer is over them. The owner, with two captures of a Board epic row at rest and under the pointer: "if you look here, the outline is taking up space, so the page reflows when an element gets outlined". Measured from his captures: the row is about 75 px tall at rest and about 89 px under the pointer, and the ticket number line moves down about 8 px.


## Read first
- `AGENTS.md`; the ticket (`docket show docket-4kb.24` in the main checkout `~/dev/utils/docket`).
- The `diagnosing-bugs` skill (reproduce first), `tdd`, `verify-before-claiming`.
- `crates/docket-window/src/overview.rs` (`tile`, around lines 416-480: the epic row; it always has a 1 px border, drawn in the background colour until hover or focus), `crates/docket-window/src/number.rs` (the copy-number control, changed to the kit icon button in pull request 247: `Presentation::Board` uses opacity with `group_hover("board-number")`; `named_line`, `reveal`), `board.rs` (cards, around 847-875). Base tip is 289473d.


## Tickets
docket-4kb.24. Start with `docket update <id> --status in_progress` for each unclaimed ticket in ~/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- A lead, not a conclusion: the border is always present so it should not take space; what appears on hover is the copy-number button, which may be taller than the text line it shares, or may not be laid out at all until hover. Prove which before fixing.
- Reproduce first: a window test that renders the Board's epic overview, measures an active epic row and the row below it at rest, moves the pointer over the row, redraws and measures again. It must fail on 289473d showing the height or position change. If it does not reproduce at the test seam, find what differs from the real window (pointer position over the number line, the focusable state, a tooltip, the finished-epic variant) before changing anything; tell me if you cannot reproduce it.
- Fix at the cause so bounds are identical at rest, on hover and with keyboard focus. Prefer fitting the control to the line (or reserving its box at rest) over making every row taller; say which you chose and by how many pixels any resting row changed. If a resting row's size must change, stop and ask me first.
- Then one table-driven test over every row kind that shows an outline or the copy button, each at 658 and 1198, asserting the row's bounds and the next row's origin are identical at rest, hovered and focused: Board epic rows (active and finished), Board cards, Backlog rows, Work approvals rows, Timeline rows, List rows, Inbox rows if merged by then. Adding a row kind to the table must be one line, so the next hover control cannot bring this back.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 289473d5d06b29f04be24cf1aa9b6b5695aa513b: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- The Design line below is the launcher's fixed form: the outline and the copy button look the same; only the jump goes away.
- No restyling of the outline or the button.


## Scope and boundaries
- Allowed: `overview.rs`, `number.rs`, `board.rs` and the other row views only where the test finds the same fault; tests.
- Running beside you: the Inbox (docket-y88, a new Decisions tab), the stalled count (docket-4kb.22, footer number and Work approvals grouping), a flaky-test hunt (docket-hlp, tests only). Stay out of their files; tell me before changing `kit.rs` beyond an additive fix.
- Never push, open a pull request, close a ticket, or touch the owner's live window or records. Made-up data only. Do not use broad `git restore` or `git checkout` of paths; if a guard blocks a command, ask me, never retry in another shape. Do not copy ticket files into the worktree.
- Questions to me as `[docket-4kb.24 question] ...` with `hc send t1fx`.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-4kb.24 devserve up`; otherwise use the launch owner docket-hoverreflow. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-4kb.24/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 scripts/gate.sh` exits 0 after merging `origin/feat/docket-dnc.37.3-split-desk`, the worktree is clean and committed, before and after captures of the Board epic overview with one row hovered are saved under `builds/docket-4kb.24/evidence/hover-1198/{before,after}.png` in the main checkout (through `Request::Shot`), and the report (the proven cause, the failing measurement before the fix, the fix, the table of row kinds checked, review, Not verified, a Try it for the owner) is sent as `[docket-4kb.24 report] PATH`.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
