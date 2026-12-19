# Brief: docket-lqi.23

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-macrun on fix/docket-lqi.23-mac-run. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-lqi.23`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-lqi.23 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-lqi.23 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-lqi.23/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-lqi.23 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-lqi.23/report.md, not inside this worktree. Then run `hc send t1fx "[docket-lqi.23 report] ~/dev/utils/docket/builds/docket-lqi.23/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Build docket-lqi.23: make the full hosted Mac test run pass after the six merged Mac slices, without weakening any test and without changing Linux. You work on Linux; you cannot run a Mac. You diagnose from the failed run's log and the code, fix, and I start the hosted run on your branch after I push it.


## Read first
- `AGENTS.md`; the ticket (`docket show docket-lqi.23` in the main checkout `~/dev/utils/docket`); `docs/platform.md` and the Mac spec it names.
- The failed run's log, saved at `/tmp/claude-1000/s/154433767668/scratchpad/macfail.log` (failed steps only; long lines). Read every panic message in full: the ticket lists eight failing tests with the first line of each.
- `.github/workflows/macos.yml` (read only) for exactly what the hosted run executes and in what order.
- `diagnosing-bugs` skill.


## Tickets
docket-lqi.23. Start with `docket update <id> --status in_progress` for each unclaimed ticket in ~/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- Reproduce on Linux wherever the cause is not Mac-only. For the two `docket-cli` `help.rs` failures ("must be a private directory owned by the current user (0700)"): find the check (the Mac runtime folder from the folders slice), find what folder the tests pass and with what mode, and decide from the spec whether the test must create a 0700 folder or the check is wrong for that case. A Linux test that runs the same policy (the platform crate already drives Mac policy on Linux in tests) must fail before the fix.
- For the six `docket-window` failures: establish per test whether the cause is text width with the Mac system font (native chrome and fonts slice), the title bar's height or inset, or something else. The headless tests should not depend on the host's fonts: check what font the headless window uses on each OS and whether the tests can pin the bundled font so both systems measure the same. If so, that is the fix, not per-OS expectations. Say what you found for each test separately; `paired_pull_changes`, `paired_preference_survives_single_fallback` and `decision_strip` may have other causes (picture loading, child process, paths).
- Where you cannot prove a cause from Linux, add the cheapest diagnostic that the next hosted run will print (an assertion message with the measured values), and say so. Plan for at most two hosted runs: batch everything into the first.
- `verify-before-claiming` and `code-review` (Standards, Spec, Risk) before the report.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against b6527d180fd1ad76ffb6688e7f2aba1f57caf905: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- No assertion is deleted or loosened to pass. A width-dependent test gets a deterministic font or a measured, explained Mac expectation.
- If a failure is a real layout fault on the Mac that would need a visible change, stop on that item and report it; do not redesign.
- No agent works on the owner's Mac.


## Scope and boundaries
- Allowed: tests and test support in `crates/docket-cli/tests/`, `crates/docket-window/src/input_tests*`, headless test setup, and product code in `crates/docket-platform` or the CLI only where a test proves a Mac fault.
- Protected, do not change: `.github/`, lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files. If the fix needs the workflow changed, tell me what and why; that needs the owner.
- This is the owner's working desktop. Heavy commands one at a time, `nice -n 19`, `CARGO_BUILD_JOBS=4`, `RUST_TEST_THREADS=4`. No ticket label on scratch terminals. Never drive, capture or close the owner's own window.
- Do not create, copy or edit ticket files. No push, no pull request, no ticket close. Questions to me with `hc send`.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-lqi.23 devserve up`; otherwise use the launch owner docket-macrun. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-lqi.23/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- `scripts/gate.sh` exits 0, the worktree is clean and committed, and you send `[docket-lqi.23 ready for mac run] <head sha>` with one line per failing test: cause, fix or diagnostic. I push the branch, start the hosted run and send you the result.
- After a passing run (or after the second run, whatever its result): the report with per-test cause and fix, what remains, review and Not verified, sent as `[docket-lqi.23 report] PATH`.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
