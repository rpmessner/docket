# Brief: docket-79v.3

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-notices on fix/docket-79v.3-notices. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-79v.3`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-79v.3 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-79v.3 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-79v.3/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-79v.3 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-79v.3/report.md, not inside this worktree. Then run `hc send t1fx "[docket-79v.3 report] ~/dev/utils/docket/builds/docket-79v.3/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Coordinators stop being woken by notices that need nothing. Chosen by the owner in the process check (question docket-q-b7a29bbe65677737): one notice per state the coordinator must act on.


## Read first
- `AGENTS.md`; `docket show docket-79v.3` in the main checkout `~/dev/utils/docket`.
- `crates/docket-core/src/question/delivery.rs` around lines 320-370 (`[docket] needs your decision in Go: ...`, `[docket] ready: ...`, `... is merged.`) and what triggers each; the tests in `crates/docket-window/src/input_tests/wake.rs` and `wake/steps.rs`. Base tip is c97e4ad.
- The `tdd` skill.


## Tickets
docket-79v.3. The coordinator has claimed the tickets. Do not change ticket status.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- First write down, as a table in the report, every notice docket sends to a terminal: the text, the trigger, who receives it, and whether the receiver must act. Then change only these two:
  1. `needs your decision in Go`: not sent to the terminal that filed the ticket (it knows). Decide from what the record holds about who filed it; if the record does not hold that, say so and propose the smallest addition before making it.
  2. `#N is merged.`: not sent to the terminal that ran the merge. Docket may not know who merged; if the only signal is that the pull request's ticket is held by, or was published from, that terminal, use the recorded hold or claim, and say what you used. If there is no reliable signal, leave this one alone and report it rather than guessing.
- `ready`, `Approved. Verify`, question answers, step results, `sent back` and `triage` are unchanged: the coordinator acts on each.
- Tests at the existing wake seam: filing from terminal A sends nothing to A and still reaches a different configured coordinator B; approving sends `ready` to the coordinator; a merge elsewhere still notifies. No test may depend on real Herdr.
- Docket must keep working without Herdr.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against c97e4ad283d778c0daca5cf33da11e0f904546dd: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Notices shown to the owner in the window are unchanged.
- No new settings.


## Scope and boundaries
- Allowed: `delivery.rs`, what it needs from the records, tests.
- Running beside you: the ticket form (docket-79v.1, `work_approval.rs`, `pickup.rs`, the Approve path) and a README pass (docket-yqz). Stay out of their files.
- Never push, open a pull request, close a ticket, or touch the owner's live window or records. Made-up data only. Do not use broad `git restore` or `git checkout` of paths; if a guard blocks a command, ask me, never retry in another shape. Do not copy ticket files into the worktree.
- After merging the tip, check for helpers left without callers and needless `crate::kit::` qualifications; warnings are denied.
- Questions to me as `[docket-79v.3 question] ...` with `hc send t1fx`.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-79v.3 devserve up`; otherwise use the launch owner docket-notices. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-79v.3/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=3 nice -n 19 scripts/gate.sh` exits 0 after merging `origin/feat/docket-dnc.37.3-split-desk`, the worktree is clean and committed, and the report (the table of all notices, what changed, the failing tests before the fix, review, Not verified, a Try it for the owner) is sent as `[docket-79v.3 report] PATH`.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
