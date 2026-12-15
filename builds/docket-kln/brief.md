# Brief: docket-kln

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-designcard on feat/docket-kln-design-card. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-kln --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-kln question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. Do not build it.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-kln/report.md, not inside this worktree. Then run `hc send t1fx "[docket-kln report] /home/rpmessner/dev/utils/docket/builds/docket-kln/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Slice 2 of design approval: the owner can review a pictured design proposal and pick an option on the question card in the window. This round is the design pass for that card: rendered options for the owner to pick from, plus all groundwork that is not visible. The visible card is built only after his pick.


## Read first
- `AGENTS.md`; `tickets/docket-kln.md` in this worktree; `docs/specs/design-approval.md` in full (slice 1 is merged: `crates/docket-core/src/question/design.rs`, `question/store/design.rs`, `crates/docket-cli/src/question/show.rs`; read `builds/docket-n63/report.md` in the main checkout `/home/rpmessner/dev/utils/docket` for what it guarantees and its rollout note).
- The window's question cards: `crates/docket-window/src/questions/` (resting and open cards, choice options, written answer, reopen), `answered.rs`, and the pull request screenshots work from docket-1ob: `crates/docket-window/src/pulls/images.rs` and the slideshow/viewer it opens ("View N screenshots" header button), with their rendered input tests.
- The look: `builds/docket-jei/herdr-match.md` and `builds/docket-jei/design.html` in the main checkout. The owner is choosing docket's overall look now (question docket-q-0b673a42ee5435e1; the recommendation is "C: Herdr look": Herdr's shapes and icons with Omarchy colours). Ask the coordinator for his pick before rendering; render in that look if it is known, otherwise in the current look and say so.
- Skills: `design-pack`, `ux-laws`, `ui-patterns`, `ux-critique`, `tdd`.


## Tickets
docket-kln. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- Not visible, build now with `tdd`: loading the proposal's images for a design question (reuse the pull request image cache and limits; loading, loaded, failed states as a declared state table, house rule: state machine skeleton with `docket-fsm`), mapping options to their change names and images, and the model-level actions pick / reopen / Neither / written answer / superseded-by, each asserted through the verdict (`design_approved`, `proposal`, `approved_option`) read from a second worktree of a scratch repo.
- Visible, after the pick: rendered input tests with real pointer clicks.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 00fe07caac52172bc8091f0d4cc8638d4731b88c: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- The owner's pick of a pictured option is the approval; "Neither", a written answer, reopen or a replacement proposal is not. He must be able to open the pictures from the resting card as well as the open card (his words on pull requests: "some way to click into the slideshow from the question card itself while it's not in the focused state").
- Same slideshow as pull request screenshots; one option's pictures are grouped by change name; he can step between options without closing it.
- A design card he cannot review (an image failed to load, a broken proposal) says why and does not offer the pick for that option.
- Design pass deliverable: two or three rendered layouts at 658 and 1198 wide with a made-up proposal (two options, two changes each, before/after pairs; one option with a failed image; an answered card; a superseded card), resting and open, plus the slideshow with the option switcher. Write `/home/rpmessner/dev/utils/docket/builds/docket-kln/design.html` with images in `design/` beside it (side by side, labelled, relative paths, no network scripts, made-up data, short recommendation at top). Send `[docket-kln design] <path>` and wait for the relay. A render-only spike is fine; do not present it as the feature.
- No real design question is created in the real store by this build: scratch repos and temporary HOME and data folders only.


## Scope and boundaries
- Allowed: `crates/docket-window/src/questions/`, the shared image/slideshow code it needs from `pulls/` (extract, do not fork: keep pull request behaviour and tests unchanged), `answered.rs`, tests, `docs/specs/design-approval.md` for corrections.
- Other builds are in nearby files: docket-of9 in `crates/docket-window/src/pulls/` (approval path) and `question/` read paths; docket-oa6 in the Your steps card; docket-jei will restyle everything after the owner's pick. Keep edits to shared files small and list overlaps in the report.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files. Functions stay under 100 lines.
- This is the owner's working desktop and other builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`; focused tests while working, the full gate once at the end. No ticket label on scratch terminals. Never drive, capture or close the owner's own window.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket. No push, no pull request, no ticket close.


## Browser checks
Confirm every image path in `design.html` resolves. No preview service.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-kln devserve up`; otherwise use the launch owner docket-designcard. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-kln/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- The page exists and the coordinator has the path.
- The non-visible groundwork is committed with its tests, and the verdict is right at every step when read from another worktree.
- The gate exits 0 with the visible card not yet built.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
