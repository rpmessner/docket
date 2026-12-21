# Brief: docket-79v.2

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-ownrequestround on feat/docket-79v.2-own-request-round. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-79v.2`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-79v.2 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-79v.2 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-79v.2/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-79v.2 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-79v.2/report.md, not inside this worktree. Then run `hc send t1fx "[docket-79v.2 report] ~/dev/utils/docket/builds/docket-79v.2/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Design round, mockups only, for docket-79v.2: tickets filed from the owner's own message start approved. The owner chose this in the process check (question docket-q-b7a29bbe65677737), in the narrow version: only the session he typed into, with his message quoted. Today he asks for a fix, the coordinator files it, and he must then approve his own request in Work approvals. Nothing from this branch merges.


## Read first
- `AGENTS.md`; the ticket (`docket show docket-79v.2` in the main checkout `~/dev/utils/docket`) and its epic docket-4kb.
- The design round rules in the `dispatch` skill (`launch.md`, Design round; `closeout.md`, step 3) and the `design-pack`, `ui-patterns`, `ux-laws` and `ux-critique` skills.
- `docket show docket-79v.2` in the main checkout, including its note from the dotfiles coordinator: that note is a hard constraint, because the dotfiles guard is what stops agents approving work.
- How approval is recorded and shown today: `crates/docket-core/src/work_approval.rs`, the go marks and their history, `docket go <id> --owner`, `crates/docket-core/src/pickup.rs`, and Work approvals in `crates/docket-window/src/go/view/` (the groups New needs your decision, Approved, Waiting on you, Stuck, In hand; Undo after Approve). `docs/specs/docket.md` on approval. The `verify-merge` skill in `.claude/skills/` for how this repo treats owner roles: an owner flag is an assertion, not identity.
- Base tip is c97e4ad.


## Tickets
docket-79v.2. The coordinator has claimed the tickets. Do not change ticket status.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- Part 1, a one-page spec at `builds/docket-79v.2/spec.md` in the main checkout, plain words. It must cover: the one creation-time form (propose the exact command, for example `docket new --owner-request TEXT ...`); that the quote is written once at creation and can never be edited, and that editing the ticket body does not touch it; what is recorded (the quote, the filing terminal, the time) and that the approval is recorded as "from your message", a different source from an owner approval, never as the owner's own click; that no other command or flag lets an agent approve work; what Undo does (parks the ticket, stops pickup, keeps the record); the states and transitions as a small table; what `docket ready --go --json` reports for such a ticket (no new or renamed keys in `ready`, `pull show` or `guard paths`; say exactly which existing field carries the source); how docket behaves without Herdr; and a plain statement of what is trusted: docket cannot verify that the owner typed the words, the guard only limits which session may use the form, and the checks left are the group in Work approvals and the Approve on the pull request. List what the dotfiles guard must enforce (a live session labelled as the owner's chat session, in its own main checkout; refused for coordinators, builds and unknown identity) as a requirement on dotfiles, not something docket does.
- Part 2, mockups of two options for how Work approvals shows these tickets: `group` (a group of its own, "Started from your message", above Approved: each row has the ticket title, the quote in the owner's words, when and by which session it was filed, and Undo); `inline` (no new group: such tickets sit in the Approved group with a "from your message" marker and the quote on a second line, Undo on the row).
- Each at 658 and 1198 with a realistic day: thirty approved tickets of which four were started from a message, quotes from eight words to forty words (the long one must wrap, not truncate), one of the four already building, one undone.
- Change folders: `own-request-658`, `own-request-1198`; one file per option, named for the option. Also publish a `today.png` in each (Work approvals on the base with the same tickets as ordinary approved rows).
- Colour must carry information: the marker for "from your message" must be distinguishable from an owner approval at a glance and must not reuse a status colour.
- Take every capture through the normal capture path (`Request::Shot`, the `capture_motion` guard).
- Captures must be honest offscreen renders of the real window from a throwaway prototype, not HTML. Each picture shows ONE option in ONE whole window and nothing else: no "today" panel, no stacked comparison, no captions drawn into the picture, no tooltip or popover covering content unless that popover is the thing shown. Nothing may overlap, clip mid-glyph or run outside its container: inspect every picture at full size and state the measured check in the report. Put today's look in separate files `today-<width>.png` that I will not attach.
- Made-up data with realistic amounts of text: long ticket titles (up to 160 characters), the longest ticket number in use (`docket-dnc.37.17`), 90-character epic names, thirty or more tickets across six epics where the screen lists tickets.
- The owner's standing taste: colour must carry information; he dislikes the typical minimalist look; the window should match Herdr's look (read the theme and existing screens); every colour from the theme; bundled Lucide icons only.
- Run the `ux-critique` skill on your own captures before sending and fix what it finds.
- One PNG per picture under this worktree's `.pi/design/docket-79v.2/<change>/<file>.png`; each file unique; at most 16 in total.
- Send `[docket-79v.2 images]` with the option names, change names and file list, and wait for the pinned commit from me before writing the report.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against c97e4ad283d778c0daca5cf33da11e0f904546dd: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Nothing is built or specified as final here: the spec is a proposal for the owner to read beside the pictures. Do not add the command, a record or a store to the product in this round; mockups may use a test-only fixture.
- Never use the owner flag or write an approval record against the real store; scratch stores only.
- The dotfiles note's refused shapes are refused here too: no agent-runnable way to set approval directly, no approval derived from editable ticket text, no new top-level key in `guard paths`.


## Scope and boundaries
- Allowed: prototype edits under `crates/docket-window/src/` and capture fixtures, and `.pi/design/`. Throwaway: nothing here is published.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files.
- This is the owner's working desktop and several other builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=2`, `RUST_TEST_THREADS=2`. No ticket label on scratch terminals. Never drive, capture or close the owner's own window; captures are offscreen with made-up data only.
- Do not create, copy or edit ticket files, and do not copy the ticket into this worktree. No push, no pull request, no ticket close. Questions to me with `hc send`.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-79v.2 devserve up`; otherwise use the launch owner docket-ownrequestround. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-79v.2/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
Design round: mockups only


## Done when
- The images are sent, I have returned the pinned commit, and the report lists each option, the overlap check, each change and one `Image: URL` line per picture.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
