# Brief: docket-1ob

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-pullimages on feat/docket-1ob-pull-card-images. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-1ob --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-1ob question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-1ob/report.md, not inside this worktree. Then run `hc send t1fx "[docket-1ob report] /home/rpmessner/dev/utils/docket/builds/docket-1ob/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
From a pull request's card in its resting (not focused) state, the owner can see that it has screenshots and open the existing slideshow with one click. Today the screenshots and the viewer only appear once the pull request is opened in the reader, so a card can be approved without ever seeing them.


## Read first
- `AGENTS.md`; `tickets/docket-1ob.md` in this worktree, including the note with the owner's correction: "the pr display does show screenshots, but maybe there should be some way to click into the slideshow from the question card itself while it's not in the focused state". The ticket's original body (that images are missing) was the coordinator's mistake; the note is the scope.
- What exists: `crates/docket-window/src/pulls/images.rs` (fetch and decode), `viewer.rs` (`Gallery::Screenshots`, the slideshow), `prose.rs` near `self.shell.screenshot(` (where a body's images become clickable), `pulls/view.rs` and `pulls/decision.rs` (the card, its resting and focused states, Approve), `questions/cards.rs` (the same card pattern for questions).
- Skills: `design-pack`, `ux-laws` (Fitts, proximity), `ui-patterns` (loading and failure states).


## Tickets
docket-1ob. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` at the rendered input-test seam (`crates/docket-window/src/input_tests/`): a resting card with images shows the entry point; a real pointer click on it opens the slideshow at the first image without focusing, approving or scrolling away; Escape returns to the same list position.
- If the entry point has loading, ready and failed states, declare them as a small table (house rule: state machine skeleton, `docket-fsm`); reuse the state the reader already has before adding one.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 747a92354c80a3a4f39d05d542bff2e43dc9ca21: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Two phases. Phase 1 is a design pass and ends with the owner's pick; phase 2 builds only what he picked.
- Phase 1: capture two or three real renders (offscreen, made-up data, local fixture images) at 658 and 1198 wide of the resting card with an entry point. For example (A) a small "3 screenshots" control beside the title; (B) a row of small thumbnails under the title, each opening the slideshow at that image; (C) if you see a better one. Show: no images, one, ten, still loading, a failed image, and the card next to its Approve control. Write `/home/rpmessner/dev/utils/docket/builds/docket-1ob/design.html` with the images in `design/` beside it: side by side, labelled, relative paths, no network scripts. (Writing these evidence files in the main checkout is allowed; nothing else there.) Then stop and send the coordinator `[docket-1ob design] <path>` and wait for the relay.
- The slideshow itself, how images are fetched, and which hosts are allowed do not change. No new fetch path: a resting card must not download every image of every pull request up front unless the design the owner picks needs thumbnails; if it does, say what that costs (requests per refresh) on the page.
- Approve is unchanged: same record, same two clicks, same head check. Opening the slideshow never counts as a visit that approves or dismisses anything.
- The owner's wording says "question card": pull request approvals are cards in the same family as question cards. Do pull request cards; say in the report whether question cards with image evidence should get the same entry point, and do not build that without his answer.
- Colours: another build (docket-jei) is restoring colour roles in the same files. Do not introduce or remove colour roles; use what the surrounding card uses.


## Scope and boundaries
- Allowed: `crates/docket-window/src/` (pulls, viewer, prose where it touches the entry point), tests, `docs/specs/docket.md`.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files. Functions stay under the lint limit of 100 lines.
- This is the owner's working desktop and other builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`; focused tests while working, the full gate once at the end. No ticket label on scratch terminals. Never drive, capture or close the owner's own window. Tests never touch the network.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket. No push, no pull request, no ticket close: the coordinator does those.
- Merge `origin/feat/docket-dnc.37.3-split-desk` before your final gate.


## Browser checks
Confirm every image path in `design.html` resolves. No preview service.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-1ob devserve up`; otherwise use the launch owner docket-pullimages. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-1ob/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Done when
- Phase 1: the page exists and the coordinator has the path.
- Phase 2 (after the pick): the rendered tests above pass at both widths; before and after captures of the resting card are in the report folder; `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exits 0.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
