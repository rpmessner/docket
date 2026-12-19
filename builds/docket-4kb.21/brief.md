# Brief: docket-4kb.21

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1fx. Read `hc --skill` before driving terminals.
- Work only in ~/dev/utils/docket-pullorder on feat/docket-4kb.21-pull-order. One writer per worktree. Start no child agents unless this brief explicitly authorizes them. Authorized without asking: the fresh test sessions this brief requires, as read-only interactive pi (`hc run --bg`, `--tools read --no-mcp --no-skills --no-context-files --no-session`) labelled `scratch=1` and `ticket=docket-4kb.21`, at most five at a time. No other child sessions.
- Run one heavy command at a time (full suites, compiles, bundlers) under `nice -n 19`. Cap parallel jobs at about a quarter of the machine’s cores using the stack’s settings (e.g. `CARGO_BUILD_JOBS`, `RUST_TEST_THREADS`, `mix test --max-cases`, `-j`). Run focused tests while working, then the full gate once at the end.
- Never push, open a PR or merge. Commit policy: granular commits authorized here. The coordinator owns publication.
- Use only the ticket repo's offline ticket and document commands: `docket`, run in the main checkout ~/dev/utils/docket (see the `tickets` skill's Ticket tool rule). Never run a tracker's service verbs or start its units. Never run `docket question`, `docket hold`, `docket release` or `docket go` on the real repo from a build. Use a scratch repo for probes.
- Never run `hc` with `XDG_RUNTIME_DIR` changed.
- Start every terminal with `hc run --label ticket=docket-4kb.21 --label scratch=1` so retire can find it in any space.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator: stop your own test sessions with `hc kill`, one plain command per line, and list their addresses in the report. Send only to your coordinator or your own authorized children.
- If a guard refuses a command, read the refusal. If it states the accepted form, use that form; otherwise do not route around it in any form, and report the exact command and refusal. Run `git commit` as its own command with `git -C <literal path>`, never chained after `cd` or other commands.
- A question for Ryan goes to the coordinator: `hc send t1fx "[docket-4kb.21 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. Silence is not an answer.
- For `Design round: mockups only`, produce only `design-pack` views under ~/dev/utils/docket/builds/docket-4kb.21/ and throwaway prototype commits on this branch. Leave separate PNGs for every option in this worktree’s `.pi/design/TICKET/NAME/FILE.png`. Run `hc send t1fx "[docket-4kb.21 images] <folder and proposed option/change names>"` for the coordinator to publish images only. Wait for the `pr-assets` commit. Report the folder, option → change mapping and each pinned URL on its own `Image: https://github.com/OWNER/REPO/blob/FULL_COMMIT/TICKET/NAME/FILE.png?raw=true` line in evidence order. No product build or Try it.
- If work would change what a user sees beyond the Design section, stop. Send the coordinator a question describing what would change. The coordinator marks the ticket and re-asks. Do not build it or change labels to bypass review.
- Write your report to ~/dev/utils/docket/builds/docket-4kb.21/report.md, not inside this worktree. Then run `hc send t1fx "[docket-4kb.21 report] ~/dev/utils/docket/builds/docket-4kb.21/report.md"`.
- If a report or question send is refused or fails, stay in this turn. Retry the same plain `hc send` every 3 minutes until delivered or 20 retries (one hour). Check `hc read` first if delivery is uncertain. Never use `--force`: it can answer the coordinator's dialog.
- After an hour of failed retries, stop and report the blocker locally with the retained report path or question.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
In Decisions → Pull requests, order the pull requests so the ones the owner can act on now come first. The owner: "in the prs tab, we should prioritize those we can take action on to the top". Groups, in order: ready for his Approve; other actions available to him (Send back is the available action, for example a conflict he can send back); then waiting on something else (evidence still being checked, already approved and waiting to merge, sent back and waiting for a fix). Within a group, oldest first. This changes order only, not how a card looks.


## Read first
- `AGENTS.md`; the ticket (`docket show docket-4kb.21` in the main checkout `~/dev/utils/docket`).
- The Pull requests tab code in `crates/docket-window/src/` (the pull list, its card states and the Approve / Send back row merged in pull request 237 at tip 7584215), how the list is ordered today, per project and under All projects, and how the Pull requests tab count is computed.
- The `tdd`, `principles` (state-machine-skeleton) and `verify-before-claiming` skills.


## Tickets
docket-4kb.21. Start with `docket update <id> --status in_progress` for each unclaimed ticket in ~/dev/utils/docket.
The coordinator creates new tickets in the main checkout and closes them after verification. Report discovered work rather than creating tickets here.

## Skills
- Tests first, at the window's input-test seam: one made-up pull request in every card state; assert the rendered order is ready to approve, then other owner actions, then waiting, oldest first inside each group; the same under All projects across two projects.
- Derive the group from the same state the card's buttons already use (one function from card state to group, as data); do not add a second source of truth for "can act".
- Stability: a pull request that becomes ready moves up on the next refresh, but the list never reorders while the pointer is over the list or a card has keyboard focus; a test clicks Approve on a card while a refresh changes another card's state and proves the click lands on the intended card.
- Keyboard order follows the visual order.
- The tab count: read what it counts today. If it counts all open pull requests, leave it and say so in the report; do not change its meaning without asking me.
- Before and after captures at 658 and 1198 with six made-up pull requests in mixed states, through the normal capture path (`Request::Shot`, the `capture_motion` guard at `server.rs:22`; a direct `shot()` draws the gap between the panels as a focused blue bar). Save them under `builds/docket-4kb.21/evidence/order-658/` and `order-1198/` as `before.png` and `after.png` in the main checkout.

- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 758421511cfea3d3dd696118acd99117c276d9b7: Standards then Spec (the tickets above), plus Risk for persistence, wire formats, public APIs, shared config or concurrency. Run axes in this session, without subagents. Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- The Design line below is the launcher's fixed form for a ticket without the design label; here it means no control, card, colour or layout changes. The order of the cards does change, and the owner approved that on the ticket (Visual change: No). Still take the before and after captures.
- Order only. No new headers, dividers, colours or card changes: the ticket is marked as no visual change. If you believe a group label is needed for the order to make sense, stop and ask me; that would need the owner's pictures first.
- What each card shows, its buttons, when approving is allowed and the checklist are unchanged.


## Scope and boundaries
- Allowed: the pull list's ordering code and its tests in `crates/docket-window/src/`; a pure ordering function in `docket-core` if the state it needs already lives there.
- Other builds are running in this crate (viewers docket-4kb.18, question cards docket-4kb.16, top bar docket-4kb.14, footer docket-4kb.15, the Decisions toggle docket-4kb.2, Timeline docket-4kb.19). Stay out of their files; tell me before touching `kit.rs`.
- Never push, open a pull request, close a ticket, or touch the owner's live window or records. Made-up data only in fixtures and captures; nothing from the owner's machine. Do not use broad `git restore` or `git checkout` of paths; if a guard blocks a command, ask me, never retry in another shape. Do not copy ticket files into the worktree.
- Questions to me as `[docket-4kb.21 question] ...` with `hc send t1fx`.


## Browser checks
None.

For a registered app, use `devserve`. It finds the app folder from anywhere in the worktree. If it lists several apps, choose the one under test. For user-facing work, start from this worktree with `DEVSERVE_OWNER=try-it-docket-4kb.21 devserve up`; otherwise use the launch owner docket-pullorder. Confirm `devserve ls --json` shows this worktree and owner; report unit, URL, database and browser evidence. Report startup or ownership failure rather than improvising a server. For user-facing work, use `walkthrough` to write `builds/docket-4kb.21/walkthrough.json`, seed this preview and run `walkthrough record` against it. Leave the preview running for coordinator close-out; screenshots remain required.
For an unregistered app, use separate ports and a database unique to this worktree. Registration needs operator approval.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. Hand off early only near the context limit (above about 85%), at a clean, green point, with a precise list of what remains; a table without its executor is not a stopping point. A partial report must say partial.

## Design
None: nothing a user sees changes.


## Done when
- `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 scripts/gate.sh` exits 0 after merging `origin/feat/docket-dnc.37.3-split-desk`, the worktree is clean and committed, evidence is in place, and the report (what changed, what the tab count counts, review, Not verified, a Try it for the owner) is sent as `[docket-4kb.21 report] PATH`.

## Report back
At the standing-rules report path: what changed, evidence, review findings per axis (fixed and open), remaining work, commit SHA(s) if any, and final gate output. Include a `## Try it` block for user-facing work: preview unit, owner and URL; walkthrough JSON path; seed commands with preview database settings; recording command, result and video path. Then send the report path as specified above.
