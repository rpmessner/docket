# Brief: docket-bvh

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-switchback on fix/docket-bvh-viewer-switch-back. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-bvh --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-bvh question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-bvh/report.md, not inside this worktree. Then run `hc send t1fx "[docket-bvh report] /home/rpmessner/dev/utils/docket/builds/docket-bvh/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
In the picture viewer on a design question, switching back to the first option after viewing the second does nothing (owner, 2026-12-14). Reproduce it in a rendered test, find the cause, fix it. Nothing a user sees changes except that the click works.


## Read first
- `AGENTS.md`; `tickets/docket-bvh.md` and `tickets/docket-u7y.md` in the main checkout `/home/rpmessner/dev/utils/docket` (u7y holds the owner's three reports; you do only the first).
- `crates/docket-window/src/questions/design.rs` (`show_design`), the screenshot viewer and its Paired mode, `crates/docket-window/src/input_tests/design.rs`.
- Your worktree starts from the integration branch. Before changing anything merge `origin/feat/docket-h46-paired-viewer` and `origin/fix/docket-jei-colours-back` (open pull requests on the same viewer that ship first).
- Skills: `diagnosing-bugs`, `tdd`.


## Tickets
docket-bvh. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- Reproduce first as the owner did it: open a picture from a design card, click option two's button, click option one's button; assert the shown picture changes on each click; five rounds. Variants: with and without the question file re-read between clicks, Single and Paired, and from "View N images".
- Unverified guess from a code read: `show_design` returns silently when the stored card no longer equals the live question after a re-read, or when building the viewer fails. Confirm or discard it with the test.
- If no variant fails, do not invent a fix: report exactly what you tried and observed.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 076dfe7d705e64376bb0bdc80c5535571b7f2f97: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- A click that cannot be honoured must say why in the existing error style, never do nothing. Say in the report if you add such a line.
- The stored proposal shape, the card layout, a shared Before and like-for-like pairs are docket-u7y, not this ticket.


## Scope and boundaries
- Allowed: `crates/docket-window/src/questions/`, the viewer code the fix needs, tests.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files. Functions stay under 100 lines.
- This is the owner's working desktop and other builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`; focused tests while working, the full gate once at the end. No ticket label on scratch terminals. Never drive, capture or close the owner's own window. Test data files are `.txt` or Rust. Never run owner flags from your shell.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket. No push, no pull request, no ticket close.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-bvh devserve up`; otherwise use the launch owner docket-switchback. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-bvh/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- A test that fails before the fix and passes after (or a report of every variant tried with no failure), the cause stated, the gate exits 0.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
