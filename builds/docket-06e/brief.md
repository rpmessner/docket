# Brief: docket-06e

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-readynotice on fix/docket-06e-ready-notice. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-06e`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then only the gates named under Done when for paths you touched. Builds never run the Python 3.9 check. Publish runs every gate.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-06e --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-06e question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-06e/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-06e images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-06e/report.md, not inside this worktree. Then run `hc send t1fx "[docket-06e report] ~/dev/utils/docket/builds/docket-06e/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Find out why a coordinator sometimes gets no `[docket] ready: <id>` line when the owner approves a ticket that coordinator filed minutes earlier, and fix it only if it is a fault. Diagnosis first: reproduce before changing anything.


## Read first
- `AGENTS.md`; `docket show docket-06e` in the main checkout `~/dev/utils/docket`.
- `crates/docket-window/src/wake.rs` (`collect_ready`, `dispatch`, `attempt_wake`, the receipts and their `Entry` machine), `crates/docket-core/src/question/delivery.rs` (the notice lines and the `--if working` send), the filer sidecar from pull request 258 (`docket/filers/ID`, `crates/docket-core/src/repository/store.rs`), and the tests in `crates/docket-window/src/input_tests/wake.rs`. Base tip is 6b84d25.
- The `diagnosing-bugs` and `tdd` skills.


## Tickets
docket-06e. The coordinator has claimed the tickets. Do not change ticket status.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- A window test reproducing: ticket filed by the route's coordinator (sidecar present), owner approval a few minutes later, coordinator idle at that moment, then working again. Assert what is sent and when.
- If it is a fault: the test fails on the base and passes after; one ready line reaches the coordinator at its next reachable moment unless the ticket is already building. Keep every existing wake test passing; do not weaken the 258 suppression.
- If it is by design: no product change. Leave the reproducing test in as a pin, and write the explanation in the report in two or three sentences the owner can read.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 6b84d25e126dcb5567a21f5f09464e3e21cc7c65: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
**What was seen (2026-12-16, skills project):**
- Both tickets were chores with the short three-heading body, filed by the coordinator itself minutes before the owner's approval. For neither did it get a "needs your decision in Go" line (expected since pull request 258: the filer is not told about its own ticket).
- First ticket: the ready line arrived only after the coordinator had already launched the build from its stop check.
- Second ticket (approved 19:11:35Z): no ready line ever arrived.
- In this repo the same day, ready lines for tickets I filed myself did arrive (docket-ynj, docket-06e), so it is not every time.

**Hypotheses to test, in this order:**
1. The first send is conditional on the coordinator working, is refused between turns, and the retry is withdrawn because the ticket is building by then. If so it is by design: say so with the test that shows it.
2. The filer suppression from pull request 258 leaves a receipt or baseline for the ticket (created while it was in Backlog and suppressed) that makes the later approval look already notified.
3. Approval within the startup or catch-up window after a route change is treated as baseline.
Do not stop at the first that fits: show which one the evidence supports and rule the others out with a test or a trace each.


## Scope and boundaries
- Allowed: `wake.rs`, its receipts, the delivery code and their tests. No change to notice wording, to the stop hook, or to approval rules.
- Nothing else is building in this repo.
- Never push, open a pull request, close a ticket, or touch the owner's live window or records. Made-up data and scratch stores only; never use the owner flag against the real store. Do not send test notices to real terminals. If a guard blocks a command, ask me, never retry in another shape. Do not copy ticket files into the worktree.
- Questions to me as `[docket-06e question] ...` with `hc send t1fx`.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-06e devserve up`; otherwise use the launch owner docket-readynotice. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-06e/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- The cause is stated with evidence, and either the fix or the pin test is committed; `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=3 nice -n 19 scripts/gate.sh` exits 0 after merging `origin/feat/docket-dnc.37.3-split-desk`; the worktree is clean; a short report (cause, what changed or why nothing did, the tests, Not verified) is sent as `[docket-06e report] PATH`.

## Report back
Write one file at the standing-rules report path:
- Coordinator marked this brief `Small` under Done when: use the `pr` skill’s format only (Summary, Evidence, Merge Danger), then append `## Review notes` with findings per axis and anything unverified. The coordinator creates `pr.md`.
- Otherwise: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output.

For either format, include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
