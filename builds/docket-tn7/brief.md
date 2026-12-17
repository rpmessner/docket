# Brief: docket-tn7

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-tn7-round on design/docket-tn7-chat. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-tn7`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then only the gates named under Done when for paths you touched. Builds never run the Python 3.9 check. Publish runs every gate.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-tn7 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-tn7 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-tn7/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-tn7 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-tn7/report.md, not inside this worktree. Then run `hc send t1fx "[docket-tn7 report] ~/dev/utils/docket/builds/docket-tn7/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Design round, mockups only, for docket-tn7: where "Chat about this" sits on a ticket and on the things that point at one (a question card, a step, a pull request card, a footer error), and what the window shows while the chat starts, once it is open, and when it cannot start. Nothing from this branch merges.


## Read first
- `AGENTS.md`; `docket show docket-tn7` in the main checkout `~/dev/utils/docket`.
- The design round rules in the `dispatch` skill (`launch.md`, Design round; `closeout.md`, step 3), and `design-pack`, `ui-patterns`, `ux-laws`, `ux-critique`.
- Today's ticket reader, question cards (Questions tab), Your steps, the pull request card (`crates/docket-window/src/view/`, including the shared busy button from docket-4kb.13 and Focus on the coordinator line from pull request 278).


## Tickets
docket-tn7. The coordinator has claimed the tickets. Do not change ticket status.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- Options, clearly different: `inline` (a "Chat about this" button in each item's own action row, beside its existing buttons; once a chat exists it reads "Open chat" with the chat's live/idle state); `menu` (one icon button in the item header opening a small menu with "Chat about this"; the header shows a small chat chip when one exists). A third only if you find a real reason; otherwise say why not.
- Change folders: `reader-658`, `reader-1198` (an open ticket in the reader, no chat yet and chat live); `cards-1198` (a question card, a step and a pull request card each showing the action); `states-658` (starting, open, cannot start because Herdr is down, in the footer or inline as each option would). One file per option plus `today-<width>.png`. At most 16 images.
- Honest offscreen renders through `Request::Shot` and the `capture_motion` guard; one option per whole window; nothing overlaps or clips; inspect every picture at full size and state the check.
- Made-up data with realistic text: ticket titles up to 160 characters, `docket-dnc.37.17`, 90-character epic names, real-length question and step text.
- The owner's standing taste: colour carries information; not the typical minimalist look; match Herdr's look; theme colours and bundled Lucide icons only.
- One PNG per picture under this worktree's `.pi/design/docket-tn7/<change>/<file>.png`. Send `[docket-tn7 images]` with option and change names and file list, and wait for the pinned commit from me before writing the report.
- In the report, also list what the launcher and issue-chat rules need from the skills repo (role, label, write rules, one chat per ticket, retirement when the ticket closes), as input for a skills ticket; do not design those here.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against baa7f164d3aaef690202f47cb241ff36400f7bc7: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Mockups only. Never start a real chat or coordinator; fake Herdr only.
- One chat per ticket: pressing again focuses the existing one.
- The issue chat is not the repo's owner chat and never launches or steers builds.


## Scope and boundaries
- Allowed: prototype edits under `crates/docket-window/src/` and capture fixtures, and `.pi/design/`.
- Protected: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files.
- Heavy commands one at a time, `nice -n 19`, `CARGO_BUILD_JOBS=2`, `RUST_TEST_THREADS=2`. Never drive, capture or close the owner's own window.
- No ticket files, push, pull request or ticket close. Questions to me with `hc send t1fx`.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-tn7 devserve up`; otherwise use the launch owner docket-tn7-round. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-tn7/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
Design round: mockups only


## Done when
- The images are sent, I have returned the pinned commit, and the report lists each option, the overlap check, each change, one `Image: URL` line per picture, and the skills needs.

## Report back
Write one file at the standing-rules report path:
- Coordinator marked this brief `Small` under Done when: use the `pr` skill’s format only (Summary, Evidence, Merge Danger), then append `## Review notes` with findings per axis and anything unverified. The coordinator creates `pr.md`.
- Otherwise: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output.

For either format, include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
