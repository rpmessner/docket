# Brief: docket-4kb.22

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-stalledcount on fix/docket-4kb.22-stalled-count. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-4kb.22`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-4kb.22 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-4kb.22 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-4kb.22/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-4kb.22 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-4kb.22/report.md, not inside this worktree. Then run `hc send t1fx "[docket-4kb.22 report] ~/dev/utils/docket/builds/docket-4kb.22/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Make the footer's red stalled number and the Stuck group in Decisions → Work approvals agree. The footer build found that the footer counts approved design tickets that are idle, while Work approvals has listed those as quiet since pull request 236, so the owner sees "3 stalled" in the footer and fewer rows under Stuck.


## Read first
- `AGENTS.md`; the ticket (`docket show docket-4kb.22` in the main checkout `~/dev/utils/docket`).
- `crates/docket-core/src/pickup.rs` (`dispatch`, the Pickup states), the stalled computation behind `docket stalled --json` and the footer chip (merged in pull request 245 at tip 289473d), and the Work approvals groups in `crates/docket-window/src/go/view/ledger.rs` (Waiting on you, In hand, Stuck, quiet).
- The `tdd`, `principles` (state-machine-skeleton) and `verify-before-claiming` skills.


## Tickets
docket-4kb.22. Start with `docket update <id> --status in_progress` for each unclaimed ticket in ~/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- First establish the facts with a test, before changing anything: one made-up ticket in every pickup state and every wait kind (building, held on a ticket, held on a question, held on the owner, needs design with and without a round running, in review, unclaimed, waiting for a slot); record what the footer counts, what `docket stalled --json` lists and which Work approvals group each lands in. Put that table in the report.
- Then stop and send me the table and your proposed single definition as `[docket-4kb.22 question]` BEFORE changing what `docket stalled` returns. Coordinators' Stop hooks in two other repos read `docket stalled`; a change to which tickets it lists changes when a coordinator may stop, and I must warn their coordinators first. If your proposal leaves `docket stalled` output unchanged and only changes the window, say so and carry on.
- One definition, as one function in core, used by the footer chip, `docket stalled` and the Work approvals groups; the window does not recompute it.
- Tests after: for the every-state fixture, the footer number equals the number of rows under Stuck; the chip's tooltip still points to Work approvals → Stuck.
- Do not change the JSON shape of `docket stalled`, `docket pull show` or `docket guard paths`.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 289473d5d06b29f04be24cf1aa9b6b5695aa513b: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- The Design line below is the launcher's fixed form: no control, layout or colour changes. A number may change; that is the point.
- The footer layout and the Work approvals layout stay as they are.


## Scope and boundaries
- Allowed: the stalled definition in `crates/docket-core/src/`, its use in the footer and in `go/view/ledger.rs`, tests.
- Running beside you: the Inbox (docket-y88, new message record and a Decisions tab) and a flaky-test hunt (docket-hlp, tests only). Stay out of their files.
- Never push, open a pull request, close a ticket, or touch the owner's live window or records. Made-up data only. Do not use broad `git restore` or `git checkout` of paths; if a guard blocks a command, ask me, never retry in another shape. Do not copy ticket files into the worktree.
- Questions to me as `[docket-4kb.22 question] ...` with `hc send t1fx`.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-4kb.22 devserve up`; otherwise use the launch owner docket-stalledcount. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-4kb.22/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 scripts/gate.sh` exits 0 after merging `origin/feat/docket-dnc.37.3-split-desk`, the worktree is clean and committed, and the report (the every-state table before and after, the definition kept and why, review, Not verified, a Try it for the owner) is sent as `[docket-4kb.22 report] PATH`.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
