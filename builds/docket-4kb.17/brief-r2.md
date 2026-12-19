# Brief: docket-4kb.17

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-detailgrouped on feat/docket-4kb.17-detail-grouped. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-4kb.17`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-4kb.17 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-4kb.17 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-4kb.17/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-4kb.17 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-4kb.17/report-r2.md, not inside this worktree. Then run `hc send t1fx "[docket-4kb.17 report] ~/dev/utils/docket/builds/docket-4kb.17/report-r2.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Build the owner's pick, **Grouped**, for the controls the first pass left on step cards and in an opened pull request: tools keep their words with an icon (Copy, Retry, View run); a step's two pictures sit side by side as a pair with a caption and enlarge control under each; a long command wraps inside its box with Copy at its right; in a pull request the failed and advisory checks are rows with the outcome and View run, the three evidence checks are a strip (Tickets, Design, Captured), and screenshot pairs are a Before / After grid with the caption above each picture.


## Read first
- `AGENTS.md`; the ticket (`docket show docket-4kb.17` in the main checkout `~/dev/utils/docket`); the round's report `builds/docket-4kb.17/report.md` (what the prototype did and found; the prototype branch is gone, build it properly).
- The step card code (`crates/docket-window/src/` steps, `steps.rs:553` is the command row that overflows today) and the opened pull request detail (checks, evidence summary, changes table, screenshot pairs); `kit.rs` including the busy button (pull request 237) and menu rows (240); the picked pictures in `~/dev/utils/docket-assets/docket-4kb.17/<change>/grouped.png` for `steps-658`, `steps-1198`, `pull-detail-658`, `pull-detail-1198`, `pull-list-658`.
- The dispatch skill's `closeout.md` on design builds (evidence folders, captures).


## Tickets
docket-4kb.17. Start with `docket update <id> --status in_progress` for each unclaimed ticket in ~/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- Tests first: every restyled control does exactly what it did (copy puts the exact command bytes on the clipboard; Retry reloads the failed picture; View run opens the same link; enlarge opens the viewer on that picture); each has a keyboard name and is reachable by Tab in visual order.
- The command wraps on whole arguments inside its box and never runs under Copy or past the panel edge at 658, 1198 and the minimum pane with a 160-character command; Copy keeps its place.
- The evidence strip (Tickets, Design, Captured) is status, not three buttons: no hover or pressed face, no pointer cursor, not a tab stop; the owner was told in the question that this strip risks looking like buttons, so make it read as status (the review will check this in the capture).
- Refresh on the pull list uses the kit busy button in place; the Approve / Send back row from pull request 237 is byte-identical in bounds.
- Nothing that changes a record is icon-only; a link that jumps carries no dropdown chevron.
- Evidence for the pull request: whole-window offscreen captures before and after, same made-up data, one folder per change in `builds/docket-4kb.17/evidence/<change>/{before,after}.png` (main checkout), change names exactly: `steps-658`, `steps-1198`, `pull-detail-658`, `pull-detail-1198`, `pull-list-658`. Compare your after pictures with the picked ones and list every visible difference in the report.
- A measuring test at the narrowest pane, 658 and 1198 with 160-character titles and the longest ticket number (`docket-dnc.37.17`): no text crosses its row or container, enters a neighbouring column, or is cut without an ellipsis in its own cell.
- Run `ux-critique` on the captures; `verify-before-claiming`; `code-review` (Standards, Spec, Risk).

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 1ac434d970db6621fd9838393bb47fb98e8b1997: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Option picked: Grouped (docket-q-4ae8329c8ecbc14d). I had recommended the other option; the owner chose this one, build it as pictured.
- Restyle only: no new controls. No Refresh inside the opened pull request and no manual Retry for a failed step notification (the round suggested both; they are not part of this).
- What each control does, the checklist rules and when approving is allowed are unchanged.
- Use the Rail kit (`crates/docket-window/src/kit.rs`, merged) for any control you touch.
- If the picked picture and a rule in core disagree, stop and ask me.


## Scope and boundaries
- Allowed: step card and pull request detail view code in `crates/docket-window/src/`, the pull list's Refresh control, `kit.rs` additively, their tests.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files.
- This is the owner's working desktop and several other builds are running. Heavy commands one at a time, `nice -n 19`, `CARGO_BUILD_JOBS=2`, `RUST_TEST_THREADS=2`. No ticket label on scratch terminals. Never drive, capture or close the owner's own window; captures are offscreen with made-up data only.
- The tip is 1ac434d. Still to merge, each returning for one more merge of the tip: viewers (docket-4kb.18), top bar (docket-4kb.14), footer (docket-4kb.15). Running: Timeline actions (docket-4kb.19), pull request list order (docket-4kb.21, order only, in the pull list). You own step cards and the opened pull request's detail. Merge the integration branch before you start and again before your final captures. Take captures through the normal capture path (`Request::Shot`, the `capture_motion` guard at `server.rs:22`): a direct `shot()` draws the gap between the panels as a focused blue bar. Combined gates have failed three times today on leftovers: after merging the tip, check for helpers left without callers and for `crate::kit::` qualifications where `kit` is imported.
- Do not create, copy or edit ticket files. No push, no pull request, no ticket close. Questions to me with `hc send`.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-4kb.17 devserve up`; otherwise use the launch owner docket-detailgrouped. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-4kb.17/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
docket-4kb.17 docket-q-4ae8329c8ecbc14d 314219f8d6cd07a49094ff8c07f4bcf94a174e1d50a683fa79fd560282e9f631 Grouped


## Done when
- `scripts/gate.sh` exits 0 after merging `origin/feat/docket-dnc.37.3-split-desk`, the worktree is clean and committed, evidence is in place, and the report (what changed, differences from the pick, review, Not verified, a Try it for the owner) is sent as `[docket-4kb.17 report] PATH`.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
