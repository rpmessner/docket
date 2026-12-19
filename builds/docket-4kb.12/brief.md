# Brief: docket-4kb.12

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-panesround on feat/docket-4kb.12-panes-round. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-4kb.12`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-4kb.12 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-4kb.12 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-4kb.12/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-4kb.12 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-4kb.12/report.md, not inside this worktree. Then run `hc send t1fx "[docket-4kb.12 report] ~/dev/utils/docket/builds/docket-4kb.12/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Design round, mockups only, for docket-4kb.12: panes like Herdr. The owner sent a picture of Herdr beside docket: "let's also steal the way herdr is handling its sidebar and content windows instead of" docket's hairline divider. In Herdr the sidebar and each terminal are separate rounded panels with their own border and a gap between them; the focused one has a lighter, brighter border. Nothing from this branch merges.


## Read first
- `AGENTS.md`; the ticket (`docket show docket-4kb.12` in the main checkout `~/dev/utils/docket`) and its epic docket-4kb.
- The design round rules in the `dispatch` skill (`launch.md`, Design round; `closeout.md`, step 3) and the `design-pack`, `ui-patterns`, `ux-laws` and `ux-critique` skills.
- The window frame, split and divider code in `crates/docket-window/src/` (view.rs, view/panes.rs, the divider and its drag), and where keyboard focus between the two sides is tracked.
- The owner's two reference crops are at `/tmp/claude-1000/-home-rpmessner-dev-utils-docket/77546495-9cd5-4674-bc5e-0617ea6d19bf/images/91.png` (Herdr) and `92.png` (docket today): look at them for radius, border weight, gap and focus colour, do not copy them anywhere.


## Tickets
docket-4kb.12. Start with `docket update <id> --status in_progress` for each unclaimed ticket in ~/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- Two or three options that differ in how far they go: `panels` (two rounded bordered panels with a gap; the focused one brighter; tabs inside each panel); `panels-inset` (the same with the top bar and footer also as panels, so the whole window is panels on a darker background); add another only if clearly better. State the radius, border, gap and colours used, taken from the theme.
- Each at 658 (one panel) and 1198 (two), with focus on the ticket side and, in a second file, on the Decisions side.
- Change folders: `panes-658`, `panes-1198`; files `<option>.png` and at 1198 also `<option>-decisions-focused.png`.
- Measure the width each side loses to gaps and borders and re-run the existing narrow-pane overflow tests against the prototype; report any that fail.
- Captures must be honest offscreen renders of the real window from a throwaway prototype, not HTML. Each picture shows ONE option in ONE whole window and nothing else: no "today" panel, no stacked comparison, no captions drawn into the picture, no tooltip or popover covering content unless that popover is the thing shown. Nothing may overlap, clip mid-glyph or run outside its container: inspect every picture at full size and state the measured check in the report. Put today's look in separate files `today-<width>.png` that I will not attach.
- Made-up data with realistic amounts of text: long ticket titles (up to 160 characters), the longest ticket number in use (`docket-dnc.37.17`), 90-character epic names, thirty or more tickets across six epics where the screen lists tickets.
- The owner's standing taste: colour must carry information; he dislikes the typical minimalist look; the window should match Herdr's look (read the theme and existing screens); every colour from the theme; bundled Lucide icons only.
- Run the `ux-critique` skill on your own captures before sending and fix what it finds.
- One PNG per picture under this worktree's `.pi/design/docket-4kb.12/<change>/<file>.png`; each file unique; at most 16 in total.
- Send `[docket-4kb.12 images]` with the option names, change names and file list, and wait for the pinned commit from me before writing the report.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 54801811124c59f3cb0c927a8e9f59c67fc37d3b: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- What each side contains is unchanged. Dragging the gap still resizes.


## Scope and boundaries
- Allowed: prototype edits under `crates/docket-window/src/` and capture fixtures, and `.pi/design/`. Throwaway: nothing here is published.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files.
- This is the owner's working desktop and several other builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=2`, `RUST_TEST_THREADS=2`. No ticket label on scratch terminals. Never drive, capture or close the owner's own window; captures are offscreen with made-up data only.
- Do not create, copy or edit ticket files, and do not copy the ticket into this worktree. No push, no pull request, no ticket close. Questions to me with `hc send`.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-4kb.12 devserve up`; otherwise use the launch owner docket-panesround. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-4kb.12/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
Design round: mockups only


## Done when
- The images are sent, I have returned the pinned commit, and the report lists each option, the overlap check, each change and one `Image: URL` line per picture.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
