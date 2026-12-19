# Brief: docket-y88

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-inboxround on feat/docket-y88-inbox-round. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-y88`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-y88 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-y88 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-y88/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-y88 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-y88/report.md, not inside this worktree. Then run `hc send t1fx "[docket-y88 report] ~/dev/utils/docket/builds/docket-y88/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Design round, mockups only, for docket-y88: an inbox for what agents tell the owner. The owner: "maybe we should also have a section for answers that you give; lots of times you will answer inline, but so much is happening i cannot see it in between the other things; maybe we can have like an inbox or something that lets you read answers from agents and dismiss them or save them, probably should do a full design pass first". The same day he asked: "why do we have two separate sections for 'your steps' in its own tab and under work approvals there's 'waiting on you'". Today an agent's answer to something he asked exists only in a terminal's scrollback, between tool output and automated notices. Nothing from this branch merges.


## Read first
- `AGENTS.md`; the ticket (`docket show docket-y88` in the main checkout `~/dev/utils/docket`) and its epic docket-4kb.
- The design round rules in the `dispatch` skill (`launch.md`, Design round; `closeout.md`, step 3) and the `design-pack`, `ui-patterns`, `ux-laws` and `ux-critique` skills.
- How questions and steps are stored and shown today: `crates/docket-core/src/question/`, the steps records, Decisions tabs (Questions, Your steps, Pull requests, Work approvals, Answered) in `crates/docket-window/src/`, and the "Waiting on you" group in `go/view/ledger.rs` (approved tickets stopped on an owner step or open question; each row only links to it).
- `docs/specs/docket.md` for how records and decisions are specified; the root rule "Herdr runs, docket records" in `AGENTS.md`: what is live belongs to Herdr, the record belongs to docket.
- The merged Rail kit (`kit.rs`) and the panels frame. Base tip is 1ac434d.


## Tickets
docket-y88. Start with `docket update <id> --status in_progress` for each unclaimed ticket in ~/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- Part 1, a short spec at `builds/docket-y88/spec.md` in the main checkout (one page, plain words): what a message is (who wrote it, about which ticket or question of the owner's, a title, a body in Markdown, optional evidence links), how an agent files one (a `docket` command; propose its name and arguments), its states as a small table (unread, read, saved, dismissed; what each transition does and whether it can be undone), what qualifies (an answer to something the owner asked, a finding he needs, something ready to try) and what does not (progress chatter, anything that needs his decision, which stays a question, and anything he must do, which stays a step), how long dismissed ones are kept, and how it relates to Questions, Your steps, Answered and Waiting on you. Say plainly whether Waiting on you should stay, move or go, and why.
- Part 2, mockups of two or three clearly different options for where the inbox lives and how a message reads, for example: `tab` (a sixth Decisions tab, a list with a reading pane; unread count on the tab); `feed` (one "For you" stream at the top of Decisions that interleaves messages with the questions and steps waiting on him, so there is one place to look); `drawer` (a bell in the top bar opening a panel over the window). In each: reading a long message, Dismiss, Save, the saved view, and how unread is shown. Colour must carry information; no minimalist emptiness; match Herdr's look.
- Each at 658 and 1198 with a realistic day: thirty messages from four agents, some three lines and some thirty with a table and a code block, six answering the owner's own questions (quote his question above the answer), five unread, three saved.
- Change folders: `inbox-658`, `inbox-1198` (the list with one message open), `inbox-saved-658`, `inbox-saved-1198` (the saved view); one file per option, named for the option.
- Also publish a `today.png` in each change folder (the Decisions side as it is on the base with the same tickets): the owner's question shows Before beside each option, and without a Before he loses the side-by-side grid.
- Take every capture through the normal capture path (`Request::Shot`, the `capture_motion` guard at `server.rs:22`): a direct `shot()` draws the gap between the panels as a focused blue bar.
- Captures must be honest offscreen renders of the real window from a throwaway prototype, not HTML. Each picture shows ONE option in ONE whole window and nothing else: no "today" panel, no stacked comparison, no captions drawn into the picture, no tooltip or popover covering content unless that popover is the thing shown. Nothing may overlap, clip mid-glyph or run outside its container: inspect every picture at full size and state the measured check in the report. Put today's look in separate files `today-<width>.png` that I will not attach.
- Made-up data with realistic amounts of text: long ticket titles (up to 160 characters), the longest ticket number in use (`docket-dnc.37.17`), 90-character epic names, thirty or more tickets across six epics where the screen lists tickets.
- The owner's standing taste: colour must carry information; he dislikes the typical minimalist look; the window should match Herdr's look (read the theme and existing screens); every colour from the theme; bundled Lucide icons only.
- Run the `ux-critique` skill on your own captures before sending and fix what it finds.
- One PNG per picture under this worktree's `.pi/design/docket-y88/<change>/<file>.png`; each file unique; at most 16 in total.
- Send `[docket-y88 images]` with the option names, change names and file list, and wait for the pinned commit from me before writing the report.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 1ac434d970db6621fd9838393bb47fb98e8b1997: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Nothing is built or specified as final here: the spec is a proposal for the owner to read beside the pictures. Do not add a record type, a command or a store to the product in this round; the mockups may use a test-only fixture.
- Messages are a record (docket), not a live terminal view (Herdr). Docket must work without Herdr.
- A message never asks for a decision and never replaces a question or a step.


## Scope and boundaries
- Allowed: prototype edits under `crates/docket-window/src/` and capture fixtures, and `.pi/design/`. Throwaway: nothing here is published.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files.
- This is the owner's working desktop and several other builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=2`, `RUST_TEST_THREADS=2`. No ticket label on scratch terminals. Never drive, capture or close the owner's own window; captures are offscreen with made-up data only.
- Do not create, copy or edit ticket files, and do not copy the ticket into this worktree. No push, no pull request, no ticket close. Questions to me with `hc send`.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-y88 devserve up`; otherwise use the launch owner docket-inboxround. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-y88/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
Design round: mockups only


## Done when
- The images are sent, I have returned the pinned commit, and the report lists each option, the overlap check, each change and one `Image: URL` line per picture.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
