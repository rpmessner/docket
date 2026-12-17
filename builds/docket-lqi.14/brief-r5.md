# Brief: docket-lqi.14

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-swipefix on fix/docket-lqi.14-swipe-mac. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-lqi.14`, at most five at a time. No other child sessions.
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
- Write your report to ~/dev/utils/docket/builds/docket-lqi.14/report-r5.md, not inside this worktree. Then run `hc send t1fx "[docket-lqi.14 report] ~/dev/utils/docket/builds/docket-lqi.14/report-r5.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Make two-finger swipe Back and Forward work in Docket on the owner's Mac (docket-lqi.14). Merged as pull request 282 at baa7f16 and installed there, it does nothing: a two-finger swipe neither goes back nor forward. The Mac's Trackpad setting "Swipe between pages" is "Swipe with two or three fingers" (owner, docket-q-d670da45977593d1), so macOS allows two-finger page swipes.


## Read first
- `AGENTS.md`; `docket show docket-lqi.14` in the main checkout `~/dev/utils/docket`; `builds/docket-lqi.14/report-r4.md` and `pr.md` there (the AppKit `trackSwipeEvent` design and its eligibility rules).
- The code as merged: the platform gesture adapter in `crates/docket-platform` and the window routing (`history_swipe`, the root bubble, Graph and tab strip claims).
- GPUI's macOS event path in the pinned GPUI source (`cargo metadata` gives the path): how `scrollWheel:` becomes a GPUI `ScrollWheelEvent`, which NSEvent fields survive (phase, momentum phase, precise deltas, `isDirectionInvertedFromDevice`), and whether the handler runs inside the native `scrollWheel:` call or later. `trackSwipeEvent` must be called on the live NSEvent during that call.


## Tickets
docket-lqi.14. The coordinator has claimed the tickets. Do not change ticket status.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `diagnosing-bugs`: list every reason the merged path can do nothing on a real trackpad (the event never reaches our handler; it arrives without phase or precise-delta information; it arrives after AppKit's call returned; a vertical scroller or the board claims it first; `isSwipeTrackingFromScrollEventsEnabled` is read wrongly for the "two or three fingers" setting; the completion block never fires), and say from the code which ones are real. Fix every real one.
- `tdd` where a seam exists (eligibility, routing, completion), with tests that fail before.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against baa7f164d3aaef690202f47cb241ff36400f7bc7: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- No owner trace scripts, run.py steps or log reading by the owner. The owner's only role is to swipe in Docket as normal.
- If the code alone cannot settle the cause, add a small diagnostic that docket always keeps (a bounded ring in docket's own log, recording for each horizontal scroll start: phase, precise deltas, eligibility verdict and reason, whether tracking was called and its completion), readable later by the Mac docket coordinator with a docket command. No private data in it. Propose it to me before building.
- Keep AppKit deciding the gesture; no distance-based navigation.


## Scope and boundaries
- Branch `fix/docket-lqi.14-swipe-mac` in worktree `~/dev/utils/docket-swipefix`, from the integration tip. Commit there; never push or open a pull request.
- Other builds running: docket-21m (`machines/`), docket-lqi.11 (Mac child PATH and focus). Ask me before touching their files.
- Questions to me as `[docket-lqi.14 question] ...` with `hc send t1fx`. If a guard blocks a command, ask me.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-lqi.14 devserve up`; otherwise use the launch owner docket-swipefix. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-lqi.14/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- The report names the cause(s) with the code lines that prove each, and the fix; tests pass; `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exits 0; report sent as `[docket-lqi.14 report] PATH`. I run GitHub's macOS build on it before anything reaches the owner.

## Report back
Write one file at the standing-rules report path:
- Coordinator marked this brief `Small` under Done when: use the `pr` skill’s format only (Summary, Evidence, Merge Danger), then append `## Review notes` with findings per axis and anything unverified. The coordinator creates `pr.md`.
- Otherwise: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output.

For either format, include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
