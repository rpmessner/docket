# Brief: docket-6wr

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t2j6. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-pairbuild on feat/docket-6wr-pair-screens. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `pi --model anthropic/claude-opus-5-5 --tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-6wr`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working. Use the Done when command for the final gates.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-6wr --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t2j6 "[docket-6wr question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views at ~/dev/utils/docket/builds/docket-6wr/evidence/design-pack.md (and any extra views under ~/dev/utils/docket/builds/docket-6wr/evidence/) and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t2j6 "[docket-6wr images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-6wr/report-r2.md, not inside this worktree. Then run `hc send t2j6 "[docket-6wr report] ~/dev/utils/docket/builds/docket-6wr/report-r2.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Finish docket-6wr: pairing as a centered sheet, already built at HEAD 3a91024e on feat/docket-6wr-pair-screens. Apply the owner's second pick for the Pairing button and make the gate pass.

This round, from the previous session's handoff:

The previous session ran out of context at HEAD 3a91024e, with a clean worktree. The gate fails on nine topbar and projects tests, all caused by the width of the Pairing button.

Owner picks in force:
- The Centered sheet for the pairing screens (docket-q-8eec9a59241cf01d) is already built. Keep it.
- "Collapse to icon" for the Pairing button (docket-q-238ab94e4228bfdc, option A). The approved picture A shows the icon at 1198 with many projects. The button shows words only when they fit without taking width another top-bar control needs. Otherwise it shows the arrows icon, with the waiting badge beside it. Measured: words 68 px, icon 36 px, plus an 8 px gap.

Known facts: the +N more chip (view/picker/shortcuts.rs ~418-457) opens the picker with the hidden projects.

Do now, in order:
1. Tests 1-4 (projects::narrow_project_badges, projects::project_marks_leave_room_for_overflow_and_shorten_long_names, topbar::all_projects_chip_is_pinned_first_with_divider_and_stable_coordinates, topbar::selected_in_place): add a test that opens the +N more chip and checks that each project or mark these tests name is listed there and opens. If one isn't, fix the product. Only then change the name each test expects to one that still fits. Keep every other assertion, including the pinned chip's exact coordinates in the third test. Write each change down.
2. Tests 5-8 (topbar::arrows_change_project_and_tab_reaches_picker, topbar::arrows_traverse_pinned_all_projects_tab, topbar::request_button_fits_with_many_projects_and_opens_by_keyboard, topbar::six_waiting_projects_keep_the_last_selection): reproduce each at its failing width by printing the bounds of the focused tab, the request buttons and the pinned All projects chip, with and without the reservation. Find the real cause and fix it in the product. Don't change these four tests.
3. The reservation must not clip the request button's right border at 1198. The last capture showed it clipped.
4. Recapture the seven sheet after-views, plus bar-1198-dark and bar-658-light with the request open. Retake every before at f538a2dc. Update evidence/manifest.json so every view has a before and after.
5. Run the locked gate. Report with a table of every test whose expectation changed and why.

Stop and ask only if a behaviour test can't pass without being changed.


## Read first
- `AGENTS.md`; in the main checkout `~/dev/utils/docket`: `docket show docket-6wr`, `docket question show docket-q-8eec9a59241cf01d` and `docket question show docket-q-238ab94e4228bfdc`.
- `builds/docket-6wr/report.md`, `builds/docket-6wr/evidence/manifest.json`, and the latest gate failure log `builds/docket-6wr/gate-fail-8.log`.
- `docs/specs/visual-system.md`; the top bar, project header and picker code in `crates/docket-window` (`view/picker/shortcuts.rs` ~418-457).


## Tickets
docket-6wr. The coordinator has claimed the tickets. Do not change ticket status.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `diagnosing-bugs` for tests 5-8: reproduce with bounds dumps before changing code.
- `tdd` at the window seam (`input_tests`, `Request::Shot`).
- `ux-critique` on your captures against the approved pictures; `code-review`, `verify-before-claiming`.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 273a7b1e40c8d3fb3507616b6f4764cd74281c4b: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings before the final gate.

## Decisions already made
- Owner picks in force: 'Centered sheet' (docket-q-8eec9a59241cf01d, built; keep it) and 'Collapse to icon' (docket-q-238ab94e4228bfdc).
- The protocol is unchanged (docket-vbl). Security copy stays as pictured. While the rule 1 gate is closed, Pair shows the Setup state.
- Real input in E2E runs only on a headless sway with its own XDG dirs, never on the shared desktop.


## Scope and boundaries
- Worktree ~/dev/utils/docket-pairbuild, branch feat/docket-6wr-pair-screens. Continue from HEAD 3a91024e. Never push or open a pull request.
- Send questions as `[docket-6wr question] ...` with `hc send t2j6`. If a guard blocks a command, ask me.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-6wr devserve up`; otherwise use the launch owner docket-pairbuild. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-6wr/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
docket-6wr docket-q-238ab94e4228bfdc 0a32e73d44797dd5b0638bdaf9098109ff066f71335dc7decd5c8e5ae3f68220 Collapse to icon

## Approved pictures
Build the owner's pick, option 'Collapse to icon' from docket-q-238ab94e4228bfdc (approved), on top of the built 'Centered sheet' (docket-q-8eec9a59241cf01d; its seven views stay as built). The approved pictures are the spec: bar-1198-dark: https://github.com/rpmessner/docket/blob/4e13edbf5cc4ae61c1bd8c63566e43e9e2d56c03/docket-6wr/bar-1198-dark/A.png?raw=true; bar-658-light: https://github.com/rpmessner/docket/blob/4e13edbf5cc4ae61c1bd8c63566e43e9e2d56c03/docket-6wr/bar-658-light/A.png?raw=true. They're also on disk under ~/dev/utils/docket-assets/docket-6wr/. Match them; anything a user sees beyond them is a question first. Evidence: real whole-window `Request::Shot` captures with made-up data in `~/dev/utils/docket/builds/docket-6wr/evidence/`, with `manifest.json` entries `{"change": "docket-6wr/<view>", "before": "before-<view>.png", "after": "after-<view>.png"}` for the seven sheet views plus bar-1198-dark and bar-658-light. Before is the integration tip f538a2dc without your change.

## Done when
- Final gate under the shared lock, run from the main checkout: `flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-6wr --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-6wr report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-6wr --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-pairbuild. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.

## Report back
Write one file at the standing-rules report path:
- Coordinator marked this brief `Small` under Done when: use the `pr` skill’s format only (Summary, Evidence, Merge Danger), then append `## Review notes` with findings per axis and anything unverified. The coordinator creates `pr.md`.
- Otherwise: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output.

For either format, include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.

## Worktree state
The worktree already holds the coordinator's work in progress: commits after 273a7b1e40c8d3fb3507616b6f4764cd74281c4b (if any) and uncommitted changes (if any). Review them before you build on them, and keep them unless your tickets say otherwise. Check with `git -C ~/dev/utils/docket-pairbuild log 273a7b1e40c8d3fb3507616b6f4764cd74281c4b..HEAD` and `git -C ~/dev/utils/docket-pairbuild status`.
