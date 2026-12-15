# Brief: docket-u7y

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-designgrid on feat/docket-u7y-design-grid. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-u7y`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-u7y --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-u7y question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under /home/rpmessner/dev/utils/docket/builds/docket-u7y/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-u7y images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-u7y/report-r2.md, not inside this worktree. Then run `hc send t1fx "[docket-u7y report] /home/rpmessner/dev/utils/docket/builds/docket-u7y/report-r2.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Build the owner's pick for docket-u7y, "Grid": a design question card shows each change once, with one shared Before beside every option's After in columns and a Pick button under each column; the picture viewer follows the same model. He hit three things while picking designs: every option opened on an identical copied Before, one pair was two unrelated screens, and (already fixed in docket-bvh) switching options looked dead.

## Read first
- `AGENTS.md`; `tickets/docket-u7y.md`.
- The approved pictures: `docket question show docket-q-3ceb888f9523f48e --json` in the main checkout (`/home/rpmessner/dev/utils/docket`), option "Grid", changes card-658, card-1198, single-658, single-1198, paired-658, paired-1198, missing-658, missing-1198. Open every one; your built screens are compared with them at close-out.
- `crates/docket-core/src/question/design.rs` (options map change names to ordered picture lists; pictures must be unique across a proposal, which is why Befores were copied), `crates/docket-window/src/questions/design.rs`, `questions/design/view.rs`, `viewer.rs`, `viewer/compare.rs`, `paired.rs`, `docs/specs/docket.md` on design questions, and the dispatch skill's design question filing (`~/dev/utils/skills/skills/dispatch/`) to see how coordinators file options today.
- This worktree starts on the reworked Herdr look branch (pull request 182), which already contains the integration branch, the paired viewer and the option-switch fix.

## Tickets
docket-u7y. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` at these seams: the core proposal model (a Before shared across options per change; old records with copied Befores stay valid and readable; the proposal hash of existing answered questions must not change); the `question new --kind design` command line contract for naming a shared Before; the headless window tests for the card (columns, Pick per column, narrow width) and the viewer (Single and Paired with a shared Before; "No Before" box and "After only" when a change has none; option switch keeps change and side).
- `verify-before-claiming` before the report; `ux-critique` on your own captures.
- Evidence: rendered before and after captures for the same eight change names as the approved pictures, made-up data with at least three options and three changes, long ask text; one folder per change under `builds/docket-u7y/evidence/`.

## Decisions already made
- A pick still approves exactly one proposal; the per-question picture limit stays; one origin for pictures stays; every option's pictures must load before Pick is enabled.
- Three options is the practical limit at the narrow width; say in the report what the card does with four or more (it must stay usable, not clip).
- Colour carries information; every colour from the theme.
- If the command line contract for filing design questions changes, list the exact change in the report under a heading "For skills": the coordinator relays it before publication.

## Scope and boundaries
- Allowed: `crates/docket-core/src/question/`, `crates/docket-cli/src/question*`, `crates/docket-window/src/questions/`, `viewer*`, `paired.rs`, their tests and fixtures, `docs/specs/docket.md`, the catalog/help text for the command.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files. Approval and merge rules for pull requests are out of scope.
- This is the owner's working desktop and other builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4`. No ticket label on scratch terminals. Never drive, capture or close the owner's own window; captures are offscreen with made-up data only. Never use an owner flag against the real store.
- Do not create, copy or edit ticket files. No push, no pull request, no ticket close.

## Browser checks
None.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
docket-u7y docket-q-3ceb888f9523f48e f78751a4945a5de2ce84b802583ada5006e296d1430f66a7bc1c626f64eb39be Grid

## Done when
- The card and viewer match the approved Grid pictures at 658 and 1198, old answered questions still open and show their pictures, the tests above pass, and `scripts/gate.sh` exits 0.
- The report has Try it, the evidence table, "For skills" if the contract changed, and what was not verified.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
