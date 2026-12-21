# Brief: docket-lqi.14

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-swipe on feat/docket-lqi.14-swipe-translate. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-lqi.14`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then only the gates named under Done when for paths you touched. Builds never run the Python 3.9 check. Publish runs every gate.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-lqi.14 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-lqi.14 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-lqi.14/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-lqi.14 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-lqi.14/report-r2.md, not inside this worktree. Then run `hc send t1fx "[docket-lqi.14 report] ~/dev/utils/docket/builds/docket-lqi.14/report-r2.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Part 2 of slice M (M11): two-finger swipes on the Mac trackpad travel back and forward through the window's history. Part 1 (pull request 228) added the trace and tests; the translation waited for the owner's trace, which is now in.


## Read first
- `AGENTS.md`; `docket show docket-lqi.14` and its parent `docket-lqi` in the main checkout `~/dev/utils/docket`; `docs/specs/macos.md` (M11) and `builds/docket-lqi.1/report.md` (Round 2) there; the part 1 records in `builds/docket-lqi.14/` there.
- `scripts/mac/trace-swipes.sh`, `scripts/mac/run.py`, `scripts/mac/checks.py` (what each trace line means, including `scroll/+2`), the history code and the Graph's pan and pinch handling in `crates/docket-window/`, and the platform seam in `crates/docket-platform/`. Base tip is 75fe1c4.
- The `tdd` and `diagnosing-bugs` skills.

**The owner's trace (work_mac, 2026-12-17, step docket-s-57fbeca304fc9a7c), verbatim:**
```
back1 scroll
back2 scroll
back3 scroll
forward1 scroll
forward2 scroll
cancel scroll/+2
RESULT: FAIL back1-scroll
```
The system does not deliver a swipe or navigate event: every gesture arrived as scroll.


## Tickets
docket-lqi.14. The coordinator has claimed the tickets. Do not change ticket status.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- First establish from the script what this trace tells you and what it does not (phases, momentum, deltas, which view received it). If the translation needs more than these summaries, write a second self-judging trace in `scripts/mac/` that prints the missing facts in at most six short lines the owner can retype, and stop: report it as the owner step and do not guess the translation.
- If the trace is enough: translate a horizontal two-finger scroll that is not consumed by a scrollable view or the Graph into one history travel per gesture, with cancellation when the gesture reverses or ends short, honouring the system's swipe-between-pages setting if it can be read, and never replaying an action. Test with recorded event sequences behind the platform seam: one travel per gesture, momentum does not travel twice, cancel travels zero times, a horizontal scroll inside a scrollable list or the Graph does not travel, the setting off travels zero times.
- Update the swipe check so its RESULT judges the new behaviour, and give the exact owner step: one command in the docket checkout on the Mac.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 75fe1c4d00e4e142cb0870549e49fe04338ab02a: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Owner rule (docket-q-bf2aaa3c4a54e7fe): builds never open or capture a window on the Mac; every interactive Mac check is the owner's, one exact command.
- Linux behaviour does not change.


## Scope and boundaries
- Allowed: swipe translation, the platform seam's scroll events, the history travel entry point, `scripts/mac/` trace and check, and their tests.
- Two other Mac builds are running (docket-lqi.5 Dock launch, docket-lqi.8 journal) and add their own Mac checks; keep yours in the swipe files.
- No agent ever acts on work_mac. Do not start a hosted macOS run; name the run in the report and I will start it.
- No details of any real machine in code, tests, comments or reports. Never push, open a pull request, close a ticket, or touch the owner's live window or records. If a guard blocks a command, ask me, never retry in another shape. Do not copy ticket files into the worktree.
- Questions to me as `[docket-lqi.14 question] ...` with `hc send t1fx`.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-lqi.14 devserve up`; otherwise use the launch owner docket-swipe. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-lqi.14/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- Either the second trace is committed and reported as the owner step (with what it will decide), or the translation is built; in both cases `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=3 nice -n 19 scripts/gate.sh` exits 0 after merging `origin/feat/docket-dnc.37.3-split-desk`, `cargo check --target aarch64-apple-darwin` on the changed crates is clean or you say why not, the worktree is clean and committed, and the report is sent as `[docket-lqi.14 report] PATH`.

## Report back
Write one file at the standing-rules report path:
- Coordinator marked this brief `Small` under Done when: use the `pr` skill’s format only (Summary, Evidence, Merge Danger), then append `## Review notes` with findings per axis and anything unverified. The coordinator creates `pr.md`.
- Otherwise: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output.

For either format, include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
