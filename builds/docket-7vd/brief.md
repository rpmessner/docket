# Brief: docket-7vd

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-allproj-round on design/docket-7vd-all-projects. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-7vd`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-7vd --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-7vd question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-7vd/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-7vd images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-7vd/report.md, not inside this worktree. Then run `hc send t1fx "[docket-7vd report] ~/dev/utils/docket/builds/docket-7vd/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Design round, mockups only, for docket-7vd: with All projects selected, Decisions shows only Questions and Pull requests; Your steps, Work approvals and Answered vanish with no explanation, while the counts in the bar still include them. The owner could not find Move to Backlog because of it: "i still don't see any way to do this in the interface". Show what All projects should do instead. Nothing from this branch merges.


## Read first
- `AGENTS.md`; the ticket (`docket show docket-7vd` in the main checkout `~/dev/utils/docket`); `docs/specs/docket.md` section 44 and the paragraphs on Work approvals, Approve all ready and receipts.
- The design round rules in the `dispatch` skill (`launch.md`, Design round; `closeout.md`, step 3) and the `design-pack`, `ui-patterns`, `ux-laws` and `ux-critique` skills. Run the critique on your captures before sending and fix what it finds.
- Establish first, with file references in the report: `view/panes.rs::decision_items` (which tabs exist per scope), `desk.rs::route_scope` (what ShowGo / ShowSteps do under All), where the Decisions badge and the bar's counts come from under All projects and whether they count steps and approvals the pane cannot show, and what the all-project Questions and Pull requests lists already do to mark each row's project.


## Tickets
docket-7vd. Start with `docket update <id> --status in_progress` for each unclaimed ticket in ~/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- Captures must be honest offscreen renders of the real window from a throwaway prototype, not HTML. Each picture shows ONE option in ONE whole window and nothing else: no 'today' panel, no stacked comparison, no captions drawn into the picture, no tooltip or popover covering other content. The owner read an earlier round's 'today' panel as part of the proposal. Put today's look in a separate file `.pi/design/docket-7vd/today-658.png` and `today-1198.png` that I will not attach to the options; nothing in an option picture may overlap, clip mid-glyph or run outside its container: check every picture at full size for that before sending.
- Two options, each at 658 and 1198, with three made-up projects of realistic names and item counts (one project with five steps and nine approved tickets, one with one of each, one with none):
  1. `combined`: Your steps, Work approvals and Answered exist under All projects and list every project's items grouped under a project heading with its letter mark and count; actions work in place per item; "Approve all ready" is offered per project group, not across projects; the Approved list is per group. Show Your steps and Work approvals (Answered only if it differs in kind).
  2. `choose`: all five tabs exist under All projects; the three that need a project show their count and, when opened, a short pane: one line saying this view is per project, then one button per project that has items ("docket · 5 steps"), each switching to that project with the same tab open. Show Your steps and Work approvals opened.
  If you find a clearly better third, add it and say why.
- In both, a count in the bar must never point at something that cannot be opened: say what each option does to the counts.
- Colour carries information; every colour from the theme; bundled icons only; buttons read as buttons at rest.
- One PNG per picture under this worktree's `.pi/design/docket-7vd/<change>/<file>.png`: change folders `steps-658`, `steps-1198`, `approvals-658`, `approvals-1198`, files `combined.png` and `choose.png`; each file unique.
- Send `[docket-7vd images]` with the option names, change names and file list, and wait for the pinned commit from me before writing the report.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 3b661f4a68712a1a4203917d413e2d1c026f909b: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- What approval, parking and steps do, and who may do them, are unchanged. Decisions with one project selected is not redesigned.
- For the combined option, say honestly what it would cost in the approval code (batch approval, receipts, locks per checkout) in the report; do not build it.


## Scope and boundaries
- Allowed: prototype edits under `crates/docket-window/src/` and capture fixtures, and `.pi/design/`. Throwaway: nothing here is published.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files.
- This is the owner's working desktop and another build is running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=3`. No ticket label on scratch terminals. Never drive, capture or close the owner's own window; captures are offscreen with made-up data only. Never write an approval, a park or any owner record to the real store.
- Do not create, copy or edit ticket files, and do not copy the ticket into this worktree. No push, no pull request, no ticket close.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-7vd devserve up`; otherwise use the launch owner docket-allproj-round. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-7vd/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
Design round: mockups only


## Done when
- The images are sent, I have returned the pinned commit, and the report lists what exists today with references, each option, what each does to the counts, the cost of the combined option, each change and one `Image: URL` line per picture.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
