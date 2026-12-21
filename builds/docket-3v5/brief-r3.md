# Brief: docket-3v5

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-listrows-round3 on design/docket-3v5-list-rows-3. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-3v5`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-3v5 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-3v5 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-3v5/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-3v5 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-3v5/report-r3.md, not inside this worktree. Then run `hc send t1fx "[docket-3v5 report] ~/dev/utils/docket/builds/docket-3v5/report-r3.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Third design round, mockups only, for docket-3v5 (List rows: the approval note overlaps the next row). The owner rejected round two with: "still have text overflowing the lists, no good on either design". Nothing from this branch merges.

What probably went wrong, to fix in this round: every round-two picture had today's broken List (overlapping text) as its top half, and the option below it had a tooltip drawn over the neighbouring row. He most likely read the overlapping text in the top half, or the tooltip, as part of the proposal. He has not said more. So this round's pictures must contain nothing that overlaps, anywhere.


## Read first
- `AGENTS.md`; the ticket (`docket show docket-3v5` in the main checkout `~/dev/utils/docket`); the round-two report `builds/docket-3v5/report-r2.md` and its pictures in `~/dev/utils/docket-assets/docket-3v5/` (`sign-*`, `line-*`, `none-*`).
- The `design-pack`, `ui-patterns`, `ux-laws` and `ux-critique` skills.


## Tickets
docket-3v5. Start with `docket update <id> --status in_progress` for each unclaimed ticket in ~/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- Honest offscreen renders of the real List from a throwaway prototype, as in round two. Rebuild the three round-two options (`sign`: green circle-check in its own narrow column before the state; `line`: the check at the start of the second line before the number; `none`: no sign, an Approved filter), with the fixed-width priority column that aligns the state words.
- Each picture shows ONE option in ONE whole window and nothing else: no "today" panel, no stacked comparison, no captions drawn into the picture, no tooltip, no popover.
- Before sending, inspect every picture at full size and prove it in the report with measured bounds from the headless window: no text run crosses its row's top or bottom edge; no text run crosses into the next column; every shortened text ends in an ellipsis inside its own cell with at least 8 px before the next column; the last visible row is either whole or the list visibly continues. Also test the worst data on purpose: a title of 160 characters, an epic name of 90 characters, the longest id in use (`docket-dnc.37.17`), a state of "Building", priority P0–P4, dates like "Changed 12d ago", at 658 and at the narrowest width the List supports. If anything overflows in the real List today apart from the approval note (for example in the date column or the filter row at narrow widths), that is part of this ticket: fix it in the prototype for all three options and list it.
- Twenty rows of made-up data of realistic length, so the list fills the window and scrolls.
- One PNG per picture under this worktree's `.pi/design/docket-3v5/<change>/<file>.png`: change folders `narrow3` and `wide3`, files `sign.png`, `line.png`, `none.png`; each file unique and different from earlier rounds.
- Send `[docket-3v5 images]` with the option names, change names and file list, and wait for the pinned commit from me before writing the report.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 3b661f4a68712a1a4203917d413e2d1c026f909b: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Rows stay one height (the list is virtualised). Sorting, filters' behaviour and click behaviour do not change.


## Scope and boundaries
- Allowed: prototype edits under `crates/docket-window/src/list/` and `drawer.rs` and capture fixtures, and `.pi/design/`. Throwaway: nothing here is published.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files.
- This is the owner's working desktop and other builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=3`. No ticket label on scratch terminals. Never drive, capture or close the owner's own window; captures are offscreen with made-up data only.
- Do not create, copy or edit ticket files, and do not copy the ticket into this worktree. No push, no pull request, no ticket close.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-3v5 devserve up`; otherwise use the launch owner docket-listrows-round3. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-3v5/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
Design round: mockups only


## Done when
- The images are sent, I have returned the pinned commit, and the report lists each option, the measured bounds proving nothing overflows, anything else you found overflowing in today's List, each change and one `Image: URL` line per picture.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
