# Brief: docket-4kb.8

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-parkbutton on feat/docket-4kb.8-backlog-button. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-4kb.8`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-4kb.8 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-4kb.8 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-4kb.8/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-4kb.8 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-4kb.8/report-r2.md, not inside this worktree. Then run `hc send t1fx "[docket-4kb.8 report] ~/dev/utils/docket/builds/docket-4kb.8/report-r2.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Build docket-4kb.8 as picked: every opened ticket the owner may park shows a visible "Move to Backlog" button in the reader's header beside the Approval menu, looking the same as the button on Work approvals rows. The owner picked "Button in the ticket" after three reports that he could not find the action; the round showed it was inside the Approval menu in all 13 ways of opening a ticket.


## Read first
- `AGENTS.md`; the ticket (`docket show docket-4kb.8` in the main checkout `~/dev/utils/docket`); the round's report `builds/docket-4kb.8/report.md` (what the prototype did and found; the prototype branch is gone, build it properly).
- The picked pictures: `~/dev/utils/docket-assets/docket-4kb.8/reader-658/button-658.png`, `reader-1198/button-1198.png`, `row-658/button-658.png` (the Board, unchanged).
- The round's diagnosis table (in the report) and `crates/docket-window/src/go/reader.rs` (Approval menu), `go/approved.rs` (the Work approvals button to match), `crates/docket-core/src/repository/write/withdrawal.rs` (who may park and when).
- The dispatch skill's `closeout.md` on design builds (evidence folders, captures).


## Tickets
docket-4kb.8. Start with `docket update <id> --status in_progress` for each unclaimed ticket in ~/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- `tdd` at the headless window, one test per way of opening a ticket in the diagnosis table (Board, List, Graph, step link, Work approvals) for a ticket approved on its own, one approved through its epic, and an undecided one: the button is visible without opening a menu wherever parking is allowed; where core refuses (a ticket with a live build, a closed ticket) it is absent or disabled with the reason shown, as the menu does today. Clicking parks the ticket and offers Undo exactly as the menu item does (one code path, not a copy). The menu keeps its other items; decide and state whether it keeps its own Move to Backlog item (recommend removing the duplicate).
- The header must still fit at the narrowest pane with a 120-character title: define and test the wrap.
- Evidence for the pull request: whole-window offscreen captures before and after, same made-up data, one folder per change in `builds/docket-4kb.8/evidence/<change>/{before,after}.png` (main checkout), change names exactly: `reader-658`, `reader-1198`, `row-658`. Compare your after pictures with the picked ones and list every visible difference in the report.
- A measuring test at the narrowest pane, 658 and 1198 with 160-character titles and the longest ticket number (`docket-dnc.37.17`): no text crosses its row or container, enters a neighbouring column, or is cut without an ellipsis in its own cell.
- Run `ux-critique` on the captures; `verify-before-claiming`; `code-review` (Standards, Spec, Risk).

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 7f8413e5b1b02374f39e535c524f86781cb5ea55: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Who may park and what parking does are unchanged. The action keeps its words. Board cards are unchanged.
- Use today's button styles; the control kit is being decided separately.
- If the picked picture and a rule in core disagree, stop and ask me.


## Scope and boundaries
- Allowed: the ticket reader header and its tests under `crates/docket-window/src/` (`go/reader.rs`, `drawer.rs` and neighbours).
- Protected, do not change: lint tables, `guard/`, `scripts/`, `.github/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`, Cargo files.
- This is the owner's working desktop and several other builds are running. Heavy commands one at a time, `nice -n 19`, `CARGO_BUILD_JOBS=2`, `RUST_TEST_THREADS=2`. No ticket label on scratch terminals. Never drive, capture or close the owner's own window; captures are offscreen with made-up data only.
- Sibling look-pass builds run now: Backlog tab (docket-4kb.9, `backlog.rs`), Board (docket-4kb.4), question card titles (docket-4kb.7), Move to Backlog in the ticket (docket-4kb.8, the reader header). Stay in your area; tell me before touching a shared helper another one needs.
- Do not create, copy or edit ticket files. No push, no pull request, no ticket close. Questions to me with `hc send`.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-4kb.8 devserve up`; otherwise use the launch owner docket-parkbutton. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-4kb.8/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
docket-4kb.8 docket-q-96eda86d539ebbe5 d3dcd1b82192191ff54726214e2bc7b284eac724e2564421afbd66e02f020be4 Button in the ticket


## Done when
- `scripts/gate.sh` exits 0 after merging `origin/feat/docket-dnc.37.3-split-desk`, the worktree is clean and committed, evidence is in place, and the report (what changed, differences from the pick, review, Not verified, a Try it for the owner) is sent as `[docket-4kb.8 report] PATH`.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
