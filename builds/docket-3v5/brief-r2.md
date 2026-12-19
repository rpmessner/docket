# Brief: docket-3v5

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-listrows-round2 on design/docket-3v5-list-rows-2. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-3v5`, at most five at a time. No other child sessions.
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
- Write your report to ~/dev/utils/docket/builds/docket-3v5/report-r2.md, not inside this worktree. Then run `hc send t1fx "[docket-3v5 report] ~/dev/utils/docket/builds/docket-3v5/report-r2.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Second design round, mockups only, for docket-3v5 (List rows: the approval note overlaps the next row). The owner rejected both first options with: "both of these options have bad formatting". Show better ones, as real renders of the window. Nothing from this branch merges.

What the first round got wrong: The first round's pictures were an HTML imitation, and both options looked cramped: (A) a bold "Approved via docket-lqi" squeezed after a shortened epic name on the second line, three text styles on one line; (B) a heavy dark chip that cut every title to a few words at 658. He did not say more than the quote above. Do not repeat either.


## Read first
- `AGENTS.md`; the ticket (`docket show docket-3v5` in the main checkout `~/dev/utils/docket`); the first round's report `builds/docket-3v5/report.md` and its pictures in `~/dev/utils/docket-assets/docket-3v5/`.
- The `design-pack`, `ui-patterns`, `ux-laws` and `ux-critique` skills. Run the critique on your own captures before sending and fix what it finds: alignment of columns, consistent baselines, one emphasis per row, nothing truncated that need not be, comfortable spacing.
- How approval is shown elsewhere in the window (the green circle-check with "Approved" in the reader and Work approvals), so the List uses the same sign.


## Tickets
docket-3v5. Start with `docket update <id> --status in_progress` for each unclaimed ticket in ~/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- Captures must be honest offscreen renders of the real List (`crates/docket-window/src/list/view.rs`) from a throwaway prototype, not HTML. Rows stay one height (the list is virtualised).
- Three options, each at 658 and 1198, the first panel of each picture being today's overlap:
  1. `sign`: a narrow fixed column holding only the green circle-check for approved tickets (empty otherwise), placed consistently (say where and why: before the state, or at the row's start); the words "Approved" / "Approved via docket-lqi" appear in a tooltip and in the reader, not in the row. Include a column heading or legend if the list has headings.
  2. `line`: the second line stays "number · epic" in muted text and, for approved tickets only, starts with the small green circle-check; no added words in the row.
  3. `none`: no approval note in the List at all, plus an "Approved" entry among the List's existing filters so he can still list approved work; the reader shows the words.
  If you find a clearly better fourth, add it and say why.
- Made-up data of realistic length: a dozen rows mixing approved directly, approved through an epic with a long id, not approved, long titles, all four states, one row selected, one hovered with its tooltip shown where an option has one.
- Colour carries information: the approval sign is the same green sign used elsewhere and must not be confusable with the Ready state dot; every colour from the theme.
- One PNG per picture under this worktree's `.pi/design/docket-3v5/<change>/<file>.png`: change folders `narrow` and `wide`, one file per option named for the option (`sign-658.png`, …); each file unique and different from the first round's.
- Send `[docket-3v5 images]` with the option names, change names and file list, and wait for the pinned commit from me before writing the report.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 508aa15d931425d90383f99c0d89056d6c23cc56: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Sorting, filters' behaviour, click behaviour and the row height do not change. Variable-height rows are out.


## Scope and boundaries
- Allowed: prototype edits under `crates/docket-window/src/list/` and `drawer.rs` and capture fixtures, and `.pi/design/`. Throwaway: nothing here is published.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files.
- This is the owner's working desktop and other builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=3`. No ticket label on scratch terminals. Never drive, capture or close the owner's own window; captures are offscreen with made-up data only.
- Do not create, copy or edit ticket files, and do not copy the ticket into this worktree. No push, no pull request, no ticket close.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-3v5 devserve up`; otherwise use the launch owner docket-listrows-round2. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-3v5/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
Design round: mockups only


## Done when
- The images are sent, I have returned the pinned commit, and the report lists each option, what your critique changed, each change and one `Image: URL` line per picture.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
