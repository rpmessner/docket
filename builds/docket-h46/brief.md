# Brief: docket-h46

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-pairedviewer on feat/docket-h46-paired-viewer. One writer per worktree. Start no child agents unless this brief explicitly authorizes them.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout /home/rpmessner/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-h46 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-h46 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. Do not build it.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-h46/report.md, not inside this worktree. Then run `hc send t1fx "[docket-h46 report] /home/rpmessner/dev/utils/docket/builds/docket-h46/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
A design pass for an optional paired mode in the screenshot viewer: the owner sees each Before and After together instead of stepping through single images. This round ends with rendered options for him to pick from, plus the non-visible groundwork (finding the pairs). The visible mode is built only after his pick.


## Read first
- `AGENTS.md`; `tickets/docket-h46.md` in this worktree (his words, what it touches and leaves alone, how to check).
- The viewer and where its images come from: `crates/docket-window/src/viewer.rs`, `crates/docket-window/src/pulls/images.rs` (how image URLs are taken from a pull request body, cache and limits), the "View N screenshots" button on the pull request card, and their rendered input tests. docket-kln is adding a design-only option switcher to `viewer.rs` on its branch (`../docket-designcard`, not merged): read it so your design composes with it, do not copy it.
- How pull request bodies lay out pairs: the `pr` skill template (a two-column `| Before | After |` Markdown table, one row per screen or state, a caption row under some pairs, "new" in a Before cell when there is no before). Real examples: `builds/docket-of9/pr.md`, `builds/docket-oa6/pr.md`, `builds/docket-1ob/pr.md` in the main checkout `/home/rpmessner/dev/utils/docket`.
- Design proposals already group images by change (`docs/specs/design-approval.md`, `crates/docket-core/src/question/design.rs`): pairs there are explicit.
- The look: option C in `builds/docket-jei/design.html` and `builds/docket-jei/herdr-match.md` in the main checkout (the owner chose the Herdr look; docket-jei is building it, not merged).
- Skills: `design-pack`, `ux-laws`, `ui-patterns`, `ux-critique`, `tdd`.


## Tickets
docket-h46. Start with `docket update <id> --status in_progress` for each unclaimed ticket in /home/rpmessner/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- Not visible, build now with `tdd`: a pure function from a pull request body to an ordered list of entries, each either a pair (before, after, caption) or a single image, with the fall-back rule (never guess: anything that is not clearly a two-column Before / After row stays single). Table-test with the real bodies above, a "new" cell, captions, images outside tables, a three-column table, HTML img tags, and a malformed table.
- Viewer mode as a small declared state table (single, paired; next, previous, toggle, open at index), unwired.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 7e7fbd33e84bcff310ca1537250123953204649d: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Paired mode is optional; single-image mode remains and stays the default until he chooses otherwise; the viewer remembers the last mode.
- Pairs come from the body's layout, never from file names alone. Unpairable content falls back to single mode and says so.
- Design pass deliverable: two or three rendered treatments at 658 and 1198 wide with made-up captures: side by side when wide; for the narrow window compare stacked, a swipe/toggle between the two, and a draggable or click-to-flip overlay if you think it is better (say which you recommend and why); the mode switch control; captions; a "new" entry with no Before; moving pair by pair with keys; the same mode on a design question's change rows. Write `/home/rpmessner/dev/utils/docket/builds/docket-h46/design.html` with images in `design/` beside it (side by side, labelled, relative paths, no network scripts, short recommendation at top). Send `[docket-h46 design] <path>` and wait for the relay.


## Scope and boundaries
- Allowed this round: the pairing function and the mode table in their own module(s) with tests; a render-only spike; the page.
- Other builds are nearby: docket-kln (`viewer.rs`, question cards), docket-jei (whole window look), docket-yye (menus, including one on pull request cards). Keep committed code in its own module and list what the build round will need to touch.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files. Functions stay under 100 lines.
- This is the owner's working desktop and other builds are running. Heavy commands one at a time, `nice -n 19` and `CARGO_BUILD_JOBS=4`; focused tests while working, the full gate once at the end. No ticket label on scratch terminals. Never drive, capture or close the owner's own window.
- Do not create, copy or edit ticket files other than through `docket` on your own ticket. No push, no pull request, no ticket close.


## Browser checks
Confirm every image path in `design.html` resolves. No preview service.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-h46 devserve up`; otherwise use the launch owner docket-pairedviewer. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-h46/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- The page exists and the coordinator has the path.
- The pairing function and mode table are committed with tests, unwired; the gate exits 0.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
