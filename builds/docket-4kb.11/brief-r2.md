# Brief: docket-4kb.11

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-bookends on feat/docket-4kb.11-reader-bookends. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-4kb.11`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-4kb.11 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-4kb.11 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-4kb.11/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-4kb.11 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-4kb.11/report-r2.md, not inside this worktree. Then run `hc send t1fx "[docket-4kb.11 report] ~/dev/utils/docket/builds/docket-4kb.11/report-r2.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Build the owner's pick, **Bookends**, for the opened ticket: an opaque panel covering its whole pane, with the number and Close pinned at the top, the state and the actions (Move to Backlog, Approval) pinned in a bar at the bottom, and the title scrolling with the body. The owner: "sometimes it doesn't actually cover the whole sidebar so you get this mix between what the sidebar contains and the ticket and there's a header and you can scroll content and there's no real visual separation or indication so it's like content just disappears".


## Read first
- `AGENTS.md`; the ticket (`docket show docket-4kb.11` in the main checkout `~/dev/utils/docket`); the round's report `builds/docket-4kb.11/report.md` (what the prototype did and found; the prototype branch is gone, build it properly).
- The reader's code (`crates/docket-window/src/drawer.rs`, `go/reader.rs`, `view/panes.rs`, and the round's reproduction described in the report: the Decisions strip or the ticket tabs left above the reader, 39 px uncovered; a half-cut line under the header). The picked pictures in `~/dev/utils/docket-assets/docket-4kb.11/reader-{narrow,658,1198}/bookends.png` and `bookends-scrolled.png`.
- The dispatch skill's `closeout.md` on design builds (evidence folders, captures).


## Tickets
docket-4kb.11. Start with `docket update <id> --status in_progress` for each unclaimed ticket in ~/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- Tests first, from the round's reproduction: with the reader open, at the minimum split, 658 and 1198, in both the Decisions side and the ticket side, the reader's bounds equal its pane's bounds (no strip or tabs showing around it) and no body line is drawn across the top or bottom bar's edge.
- The top bar gains the accent rule only once the body is scrolled; the bottom bar is always separated. Close and the bottom actions are reachable by keyboard at every scroll position; Escape and Close return to exactly where the owner was (same tab, same scroll, same selection): test each entry point (Board, List, Graph, Timeline, Backlog, Work approvals, a question's ticket link).
- With the title scrolled away only the number shows at the top: put the full title in the number's tooltip and the accessible name.
- Evidence for the pull request: whole-window offscreen captures before and after, same made-up data, one folder per change in `builds/docket-4kb.11/evidence/<change>/{before,after}.png` (main checkout), change names exactly: `reader-narrow`, `reader-658`, `reader-1198`. Compare your after pictures with the picked ones and list every visible difference in the report.
- A measuring test at the narrowest pane, 658 and 1198 with 160-character titles and the longest ticket number (`docket-dnc.37.17`): no text crosses its row or container, enters a neighbouring column, or is cut without an ellipsis in its own cell.
- Run `ux-critique` on the captures; `verify-before-claiming`; `code-review` (Standards, Spec, Risk).

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 3bc6d6b97ec2b226d39d84adce152c8cbb89ff7c: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Option picked: Bookends (docket-q-b06602a27696825e).
- Evidence: each change folder has before/after at rest; add `after-scrolled.png` beside them for the scrolled state.
- What the reader contains and what its actions do are unchanged. Use the Rail kit for Close (the square icon button with a tooltip) and the bar's buttons.
- Use the Rail kit (`crates/docket-window/src/kit.rs`, merged) for any control you touch.
- If the picked picture and a rule in core disagree, stop and ask me.


## Scope and boundaries
- Allowed: `crates/docket-window/src/` reader, drawer and the minimum needed in `view/panes.rs`, their tests.
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files.
- This is the owner's working desktop and several other builds are running. Heavy commands one at a time, `nice -n 19`, `CARGO_BUILD_JOBS=2`, `RUST_TEST_THREADS=2`. No ticket label on scratch terminals. Never drive, capture or close the owner's own window; captures are offscreen with made-up data only.
- The panels build (docket-4kb.12, t259, worktree `../docket-panels`) is changing the window frame, `view/panes.rs` and every pane's width budget right now, and you also need `view/panes.rs` to make the reader cover its pane. Keep your change there as small as possible, ask t259 with `hc send` what it has changed in that file before you edit it, and tell me what you both agreed. The approval-buttons build (docket-4kb.13, t25c) owns the pull request card.
- Do not create, copy or edit ticket files. No push, no pull request, no ticket close. Questions to me with `hc send`.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-4kb.11 devserve up`; otherwise use the launch owner docket-bookends. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-4kb.11/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
docket-4kb.11 docket-q-b06602a27696825e 9f64ee18e4d1dba2c6f9c170b0f180d83ec64022331ae885c7a6d19dc168aed2 Bookends


## Done when
- `scripts/gate.sh` exits 0 after merging `origin/feat/docket-dnc.37.3-split-desk`, the worktree is clean and committed, evidence is in place, and the report (what changed, differences from the pick, review, Not verified, a Try it for the owner) is sent as `[docket-4kb.11 report] PATH`.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
