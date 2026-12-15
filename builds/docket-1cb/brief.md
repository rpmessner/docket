# Brief: docket-1cb

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-markedpull on feat/docket-1cb-marked-pull-check. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-1cb --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-1cb question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. Do not build it.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-1cb/report.md, not inside this worktree. Then run `hc send t1fx "[docket-1cb report] /home/rpmessner/dev/utils/docket/builds/docket-1cb/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Design approval slice 5: on the Pull requests tab, a pull request for design-marked work that lacks its required lines or Before/After pictures cannot be approved, and the card lists exactly what is missing. This round is the design pass only: mockups for the owner to pick from. No product code until he answers.


## Read first
- `AGENTS.md`; `tickets/docket-1cb.md` in this worktree; `docs/specs/design-approval.md` in full, especially the pull request rules (the `Tickets:` line, `Design: TICKET QUESTION PROPOSAL OPTION`, a `Visual change: TICKET/NAME: description` line per change, a `Change | Before | After` row per change with readable images at both sides, `Captured: BASE HEAD`), the rejection list, and Build slices item 5 ("Review a marked pull").
- The pull request card today: `crates/docket-window/src/pulls/` (`cards.rs`, `approval.rs`, `decision.rs`, `images.rs`) and their rendered tests; the screenshot viewer `crates/docket-window/src/viewer.rs`.
- The approval record and verdict (merged today): `crates/docket-core/src/pull/receipt.rs`; Approve is the only writer and this slice adds one more reason it can be unavailable.
- The replay case: pull request 158 (the badge change that removed colours and was approved without any picture). `gh pr view 158 --repo rpmessner/docket --json title,body` is a read you may run once to copy its body into a fixture.
- Open work nearby: pull request 179 (docket-kln, design question card), docket-h46 (paired Before/After viewer, building), docket-jei (Herdr look, building; your mockups use the current colours and say so).
- Skills: `design-pack`, `ui-patterns` (error and empty-state wording), `ux-critique`.


## Tickets
docket-1cb. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- Design round: offscreen renders or static HTML at 658 and 1198 wide, made-up data, with realistic amounts of text (the owner asked for mockups with enough text to see wrapping).
- Build round (after his answer; do not start it): a pure check in core from pull request body + the approved proposal to a list of gaps, table-tested against every rejection in the spec, the 158 replay, then the card.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against e31e288efb813ae640f9b585056655d7ca52ac25: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Approve is unavailable until the gaps are fixed; no override button. Send back stays available and should carry the gap list to the coordinator.
- A pull request for unmarked work is unaffected and must look exactly as it does today.
- The owner dislikes minimalist UI and wants colour to carry information: the gap list should read at a glance (what is present, what is missing, per change), not as a paragraph of grey text.
- Show at least two layouts for the blocked card, for example: A, a checklist block on the card (each required item with present or missing state, missing ones first) above a disabled Approve with one line saying why; B, a compact "3 things missing" strip that expands, keeping the card short. For each: a pull request missing everything (the 158 replay), one missing a single Before picture for one change, one complete (Approve available, with the pairs one click away), and an unmarked pull request for comparison. Both widths.
- Also show what the coordinator receives on Send back in that state (plain text).
- Write `/home/rpmessner/dev/utils/docket/builds/docket-1cb/design.html` with images in `design/`, your recommendation first, then send `[docket-1cb design] <path>` and wait for the relay.


## Scope and boundaries
- This round: files under the main checkout's `builds/docket-1cb/` only, plus throwaway render code you do not commit to product paths.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files.
- This is the owner's working desktop and other builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`. No ticket label on scratch terminals. Never drive, capture or close the owner's own window; captures use made-up data only.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket. No push, no pull request, no ticket close.


## Browser checks
Confirm every image path in `design.html` resolves. No preview service.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-1cb devserve up`; otherwise use the launch owner docket-markedpull. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-1cb/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- The design page exists with both layouts, all four cases and both widths, and its path has been sent.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
