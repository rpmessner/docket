# Brief: docket-lqi.14

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-swipenav on feat/docket-lqi.14-swipe-nav. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-lqi.14`, at most five at a time. No other child sessions.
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
- Write your report to ~/dev/utils/docket/builds/docket-lqi.14/report-r3.md, not inside this worktree. Then run `hc send t1fx "[docket-lqi.14 report] ~/dev/utils/docket/builds/docket-lqi.14/report-r3.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Turn the owner's two-finger trackpad swipes on macOS into Back and Forward in the docket window (docket-lqi.14, slice M11), using the detailed trace he just ran on work_mac.


## Read first
- `AGENTS.md`; `docket show docket-lqi.14`; `docs/specs/macos.md` (M11) in the main checkout `~/dev/utils/docket`.
- `builds/docket-lqi.14/report.md` and `report-r2.md` there: what the trace records, the field format, and where gpui delivers `scrollWheel:` and `swipeWithEvent:`.
- `scripts/mac/run.py` (the `detail` mode) and the trace code merged in pull requests 228 and 271, so you read the six lines exactly as the script wrote them.

The owner's result (`RESULT: FAIL back-phases` means the trace did not match the script's expected Back phase pattern; it is a usable trace, not a verdict on navigation):

```text
back 11 PBCEPBC*/SMEMSME*+BCEBCEB* x-758:-182 y-38 b51/51 h+0
forward 11 PBCE/SMEM+BCE x624:624 y-27 b19/19 h+0
reverse 11 PBCEBCE*/SMESMES*+- x-587:-11 y-54 b233/233 h+0
graph 11 BCEBCEB*/SMEMSME*+BCEBCEB* x392:366 y-207 b144/144 h+0
off 01 PBCEBCE*/SMEMSME*+BCEBCEB* x-349:-51 y63 b213/213 h+0
RESULT: FAIL back-phases
```


## Tickets
docket-lqi.14. The coordinator has claimed the tickets. Do not change ticket status.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` at the existing gesture translation seam: feed recorded event sequences shaped like each row above and assert the navigation outcome. Rows: back gives one Back; forward gives one Forward; reverse gives no navigation (cancel); graph gives no navigation and the Graph pans; off gives no navigation.
- `diagnosing-bugs` first: explain in the report why `back` failed the phase check (two P..C runs before the momentum), and what each field means for the rule you choose, before writing the translation.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 8cc5b271ede83050559e3d2d737efe80f75e5e5e: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Owner rule (docket-q-bf2aaa3c4a54e7fe): builds never open or capture a window on the Mac. Any check that needs his trackpad is asked for as one exact step in your report; I file it.
- Navigation happens once per gesture, on the gesture's end, never replayed from momentum; a reversed gesture cancels; with Swipe between pages off, nothing navigates; over the Graph, horizontal motion pans and does not navigate.
- If these six lines cannot settle a rule, say which and propose the one extra trace row you need; do not guess.


## Scope and boundaries
- Branch `feat/docket-lqi.14-swipe-nav` in worktree `~/dev/utils/docket-swipenav`, from the integration tip. Commit there; never push, never open a pull request.
- Only the gesture translation, its tests, and the trace script if its expected pattern was wrong. No other window behaviour.
- Never put Mac paths, user names or host names in any file or commit; the six lines above are safe.
- Questions to me as `[docket-lqi.14 question] ...` with `hc send t1fx`. If a guard blocks a command, ask me.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-lqi.14 devserve up`; otherwise use the launch owner docket-swipenav. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-lqi.14/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- Tests for all five rows pass; `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exits 0 on Linux; the report gives the field reading, the rule, the evidence, and the exact owner step for the Mac check (one command per line), sent as `[docket-lqi.14 report] PATH`.

## Report back
Write one file at the standing-rules report path:
- Coordinator marked this brief `Small` under Done when: use the `pr` skill’s format only (Summary, Evidence, Merge Danger), then append `## Review notes` with findings per axis and anything unverified. The coordinator creates `pr.md`.
- Otherwise: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output.

For either format, include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
