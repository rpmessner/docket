# Brief: docket-lqi.14

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-swipeback on feat/docket-lqi.14-swipe-back. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-lqi.14`, at most five at a time. No other child sessions.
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
- Write your report to ~/dev/utils/docket/builds/docket-lqi.14/report-r4.md, not inside this worktree. Then run `hc send t1fx "[docket-lqi.14 report] ~/dev/utils/docket/builds/docket-lqi.14/report-r4.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Build docket-lqi.14: a two-finger trackpad swipe on macOS goes Back or Forward in the docket window, using AppKit's own swipe tracker to decide, with no more owner traces.


## Read first
- `AGENTS.md`; `docket show docket-lqi.14` in the main checkout `~/dev/utils/docket` (read its latest note: the owner wants no more trace steps).
- `builds/docket-lqi.14/report-r3.md` there: the paired-mode tracker probe you or a previous build added in `crates/docket-platform/src/desktop/gestures.rs` (now merged), which already starts `trackSwipeEvent` on a direct Began and records its final amount (-1 or 1 for a page, 0 for return to origin).
- How Back and Forward work today in the window (the navigation history) and how gestures reach it.


## Tickets
docket-lqi.14. The coordinator has claimed the tickets. Do not change ticket status.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` at the platform-to-window seam: feed the translation the tracker outcomes as data (completed to -1, completed to 1, returned to 0, cancelled, never started) and assert one Back, one Forward, or nothing.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against d69ef956355d983c6e7305a4ce79815f553b7ade: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- AppKit decides. Start `trackSwipeEvent` on an eligible scroll Began (precise, direct, horizontal, Swipe between pages enabled, `NSEvent.isSwipeTrackingFromScrollEventsEnabled`), exactly as Apple documents for page navigation. Navigate once when the tracker completes with a page (-1 Back or 1 Forward per the system's direction setting); a return to origin or cancel navigates nothing. Never navigate from momentum or from distance.
- With Swipe between pages off, the tracker is not started and nothing navigates.
- Over a view that consumes horizontal scrolling (the Graph pan), do not start the tracker.
- No trace mode changes and no new owner trace steps. Leave the `pair` and `detail` trace modes as they are.


## Scope and boundaries
- Branch `feat/docket-lqi.14-swipe-back` in worktree `~/dev/utils/docket-swipeback`, from the integration tip. Commit there; never push or open a pull request.
- Only the gesture translation, its eligibility, and tests. No layout or copy changes.
- Questions to me as `[docket-lqi.14 question] ...` with `hc send t1fx`. If a guard blocks a command, ask me.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-lqi.14 devserve up`; otherwise use the launch owner docket-swipeback. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-lqi.14/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- Tests for each tracker outcome, Swipe between pages off, and the Graph exclusion pass; `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exits 0 on Linux; the report gives the one owner check in plain words (in Docket on the Mac, open a ticket, swipe right with two fingers: it goes back; swipe left: forward; start a swipe and reverse it: stays put), sent as `[docket-lqi.14 report] PATH`.

## Report back
Write one file at the standing-rules report path:
- Coordinator marked this brief `Small` under Done when: use the `pr` skill’s format only (Summary, Evidence, Merge Danger), then append `## Review notes` with findings per axis and anything unverified. The coordinator creates `pr.md`.
- Otherwise: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output.

For either format, include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
