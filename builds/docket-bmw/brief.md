# Brief: docket-bmw

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-prcard-round on design/docket-bmw-pr-checklist. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-bmw`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-bmw --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-bmw question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-bmw/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-bmw images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-bmw/report.md, not inside this worktree. Then run `hc send t1fx "[docket-bmw report] ~/dev/utils/docket/builds/docket-bmw/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Design round, mockups only, for docket-bmw: a pull request card's design checklist is too long and its rows are laid out inconsistently. The owner, with a screenshot of a six-change pull request: "the pull request card can get really long and the checklist thing seems to not be consistent, sometimes the checklist is inline sometimes its on a new line". Nothing from this branch merges.


## Read first
- `AGENTS.md`; the ticket (`docket show docket-bmw` in the main checkout `~/dev/utils/docket`).
- The design round rules in the `dispatch` skill (`launch.md`, Design round; `closeout.md`, step 3) and the `design-pack`, `ui-patterns`, `ux-laws` and `ux-critique` skills. Run the critique on your captures before sending and fix what it finds.
- The cause: `crates/docket-window/src/pulls/checklist.rs`: each change is a `flex_wrap` + `justify_between` row; the name and description are capped at 320 px; the three ticks ("Visual change", "Before", "After") sit on the right when both fit and wrap underneath when they do not, so the layout depends on the description's length; every change is listed in full even when all passed. Also read how gaps and the picture-failure rows (`picture_row`) are drawn, since a failing change must stay prominent.


## Tickets
docket-bmw. Start with `docket update <id> --status in_progress` for each unclaimed ticket in ~/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- Captures must be honest offscreen renders of the real card from a throwaway prototype, not HTML. Each picture shows ONE option in ONE whole window and nothing else: no "today" panel, no stacked comparison, no captions drawn into the picture, no tooltip or popover covering content. Nothing may overlap, clip mid-glyph or run outside its container: inspect every picture at full size and state the measured check in the report. Put today's look in separate files `today-658.png` and `today-1198.png` that I will not attach.
- Made-up pull request with six visual changes with descriptions from 3 words to 30 words (like "narrow: the ticket reader shows its state with the green sign and an Approval menu in place of the Withdraw approval button."), in two states: all passed; and one change missing its After picture plus one picture too large.
- Three options:
  1. `summary`: when everything passed, one line ("Design evidence ready · 6 changes · 12 pictures") with a "Show changes" disclosure, closed by default; opened, a compact table. With a problem, only the failing changes are listed in full, first, and the passed ones are behind the same disclosure with their count.
  2. `table`: always listed, but as a fixed grid: change name and description in a flexible column using the card's full width (description on one line, shortened with an ellipsis, full text on hover), and three fixed narrow tick columns with their headings once at the top instead of repeated words on every row.
  3. `grouped`: changes that differ only by width (name-658 / name-1198) are one row with both widths' ticks, descriptions shown once; otherwise like the table.
  If a clearly better fourth exists, add it and say why.
- Each option at 658 and 1198, for both states.
- Colour carries information: passed, missing and must-replace differ by colour and by sign; every colour from the theme; bundled icons only.
- One PNG per picture under this worktree's `.pi/design/docket-bmw/<change>/<file>.png`: change folders `passed-658`, `passed-1198`, `problem-658`, `problem-1198`, files `summary.png`, `table.png`, `grouped.png`; each file unique; at most 16 in total.
- Send `[docket-bmw images]` with the option names, change names and file list, and wait for the pinned commit from me before writing the report.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 36b32670b27d0f91d8d89bbf427ad718741427bb: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- What is checked and when Approve is offered do not change. Retry on download failures stays per picture. The picture viewer is not redesigned.
- A passed check may be summarised but never hidden without a count and a way to see it.


## Scope and boundaries
- Allowed: prototype edits under `crates/docket-window/src/pulls/` and capture fixtures, and `.pi/design/`. Throwaway: nothing here is published.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files.
- This is the owner's working desktop and other builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=3`. No ticket label on scratch terminals. Never drive, capture or close the owner's own window; captures are offscreen with made-up data only.
- Do not create, copy or edit ticket files, and do not copy the ticket into this worktree. No push, no pull request, no ticket close.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-bmw devserve up`; otherwise use the launch owner docket-prcard-round. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-bmw/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
Design round: mockups only


## Done when
- The images are sent, I have returned the pinned commit, and the report lists each option, the card's height in each state per option against today's, the overlap check, each change and one `Image: URL` line per picture.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
