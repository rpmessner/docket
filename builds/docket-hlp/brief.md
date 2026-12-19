# Brief: docket-hlp

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-gateflake on fix/docket-hlp-gate-flake. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-hlp`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-hlp --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-hlp question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-hlp/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-hlp images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-hlp/report.md, not inside this worktree. Then run `hc send t1fx "[docket-hlp report] ~/dev/utils/docket/builds/docket-hlp/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Make the gate give the same answer every run. On 2026-12-15 the publish gate (`scripts/gate.sh`) failed once and passed on an immediate rerun of an unchanged tree three times (docket-4kb.5, docket-4kb.17, docket-4kb.23), each time while other builds were compiling or testing on the machine. The failing test was a `docket-window` lib test ("error: test failed, to rerun pass `-p docket-window --lib`"); its name was not recorded. Find every test that fails under load, fix each cause, and prove it.


## Read first
- `AGENTS.md`; the ticket (`docket show docket-hlp` in the main checkout `~/dev/utils/docket`).
- The `diagnosing-bugs` skill (reproduce first), `tdd` and `verify-before-claiming`.
- `scripts/gate.sh`; `crates/docket-window/src/input_tests/` and especially `input_tests/wake.rs` (it runs a test in a child process and asserts on its output, around line 144), any test using wall-clock time, `std::thread::sleep`, real timers, a real filesystem watcher or a child process. Base tip is a5f7de3; three pull requests are about to merge (footer, step cards, a Graph menu fix), so merge the integration branch before you start measuring and again before the final gate.


## Tickets
docket-hlp. Start with `docket update <id> --status in_progress` for each unclaimed ticket in ~/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- Reproduce first, and keep the evidence: run the window suite repeatedly while a second full build and test run competes for the machine, and save each run's full output to a file under your worktree's ignored `.pi/`. Use `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19` for your own runs; create the competing load with a second `nice -n 19` cargo build or test in a separate target directory, never by raising thread counts. Other builds share this machine: do not run more than one competing load at a time, and stop it when you are not measuring.
- Twenty runs under load, or stop earlier once you have three distinct failing names or the same name three times. Record every failure by test name, assertion and line. If twenty loaded runs are all green, say so plainly and then try the variations that the failed publishes had: `RUST_TEST_THREADS=3`, `CARGO_BUILD_JOBS=3`, a cold target directory.
- Fix causes, not symptoms: a simulated clock or an explicit wait on the event the test needs; a child process waited on, not timed; no longer sleeps, no retries, no ignore attributes, no raised timeouts as the fix. If a test depends on real time by design, say why and make its deadline derive from the event.
- If the cause is in product code (a race the tests exposed), stop and tell me before changing behaviour.
- Then prove it: twenty consecutive green runs under the same load, outputs kept, counts in the report.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against a5f7de3d12923a8e0ec0ad565f48a89f28c9bf8f: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- What the tests check stays the same. No test is deleted or weakened to make it pass.
- The Design line below is the launcher's fixed form: nothing a user sees changes.


## Scope and boundaries
- Allowed: tests and test support in `crates/docket-window/src/` (and other crates' tests if a failure is found there), `scripts/gate.sh` only if the gate itself is at fault (tell me first).
- The inbox build (docket-y88) is finishing in this crate; stay out of its files (`message` modules, the Inbox view).
- Never push, open a pull request, close a ticket, or touch the owner's live window or records. Made-up data only. Do not use broad `git restore` or `git checkout` of paths; if a guard blocks a command, ask me, never retry in another shape. Do not copy ticket files into the worktree.
- Questions to me as `[docket-hlp question] ...` with `hc send t1fx`.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-hlp devserve up`; otherwise use the launch owner docket-gateflake. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-hlp/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- The report lists each flaky test found with its cause and fix, the run counts before and after (how many loaded runs, how many failed, which names), and where the kept outputs are; `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 scripts/gate.sh` exits 0 after merging `origin/feat/docket-dnc.37.3-split-desk`; the worktree is clean and committed; the report is sent as `[docket-hlp report] PATH`.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
