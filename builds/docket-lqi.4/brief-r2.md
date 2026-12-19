# Brief: docket-lqi.4

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-macchecks on feat/docket-lqi.4-mac-check-scripts. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-lqi.4`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-lqi.4 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-lqi.4 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-lqi.4/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-lqi.4 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-lqi.4/report-r2.md, not inside this worktree. Then run `hc send t1fx "[docket-lqi.4 report] ~/dev/utils/docket/builds/docket-lqi.4/report-r2.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Make the two macOS owner checks runnable by typing one short command on the Mac. The owner could do neither step: both told him to paste a long block from a report file on this machine, and he answered "there's no way for me to copy from this machine and paste into the mac, the only connection is the herdr session" and "i don't see any steps here". The Mac has a checkout of this public repository and can pull; nothing can be pasted to it and no file can be sent back from it.


## Read first
- `AGENTS.md`; `docket show docket-lqi.4` and `docket show docket-lqi.14` in the main checkout `~/dev/utils/docket`.
- The two Try it blocks to turn into scripts: `builds/docket-lqi.4/report.md` (two isolated windows A and B; a control command must reach only the one addressed) and `builds/docket-lqi.14/report.md` (swipe trace with `DOCKET_TRACE_GESTURES=1`), both in the main checkout. Read the whole Try it section of each, including the instructions and expected results after the block.
- `scripts/` as it is (gate, guards) and how the gate lints shell. Base tip is 3467222; both features are merged in it.


## Tickets
docket-lqi.4. The coordinator has claimed the tickets. Do not change ticket status.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- Add `scripts/mac/check-control.sh` and `scripts/mac/trace-swipes.sh`. Each is run from the checkout root with no arguments, builds what it needs, uses only a temporary directory for config and state (never the owner's real config, records or windows), cleans up on exit, and tells him in plain numbered lines what to do in the window.
- Results must come back by eye and by typing, so each script judges its own result and ends with one short line he can read out or retype: `RESULT: PASS` or `RESULT: FAIL <short code>`, with at most six short lines above it saying what was seen. For the control check the script can decide everything itself (compare each window's state before and after each command). For the swipe trace the script cannot see his fingers: it prompts one attempt at a time ("Swipe back with two fingers now, then press Return"), reads the trace after each, and reports per attempt whether a gesture arrived and which way history moved; the final summary is one line per attempt of the form `back1 ok`, `back3 none`, short enough to retype.
- Keep the logic testable without a Mac: put the judging (trace lines in, verdict out; state before and after in, verdict out) in a function or small helper that a test feeds with recorded sample lines, and run that test in the gate on Linux. The parts that need macOS guard on `uname` and say so.
- Check the scripts with `shellcheck` if the gate has it, and by running each on this Linux machine as far as it goes without a display (the build step and the judging tests); say exactly what could not be run here.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 34672225a513a1627368135e02a238eb3e3cafe9: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- No product code changes. If a script needs something the CLI does not offer, tell me rather than adding it.
- No machine names, account names, home paths or anything about the owner's Mac in any file; the repository is public. Refer to it only as "the Mac".
- One build for both tickets: the swipe ticket (docket-lqi.14) waits on this one.


## Scope and boundaries
- Allowed: `scripts/mac/`, its tests, a line in the gate to run them, two lines in `docs/specs/macos.md` or the README naming the two commands if there is a fitting place.
- Running beside you: a mockup round for the pane divider (docket-4kb.26, `divider.rs`). Stay out of it.
- Never push, open a pull request, close a ticket, or touch the owner's live window or records. Do not use broad `git restore` or `git checkout` of paths; if a guard blocks a command, ask me, never retry in another shape. Do not copy ticket files into the worktree.
- Questions to me as `[docket-lqi.4 question] ...` with `hc send t1fx`.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-lqi.4 devserve up`; otherwise use the launch owner docket-macchecks. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-lqi.4/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=3 nice -n 19 scripts/gate.sh` exits 0 after merging `origin/feat/docket-dnc.37.3-split-desk`, the worktree is clean and committed, and the report (what each script does step by step, the exact two commands the owner types, a sample of the final output for a pass and a fail, the judging tests, what could not be run without a Mac, review, Not verified) is sent as `[docket-lqi.4 report] PATH`.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
