# Brief: docket-dnc.9 — window drawer for tickets and documents, with rendered Markdown

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-drawer on feat/docket-dnc.9-drawer. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.9 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.9/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.9 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.9/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
Clicking a ticket on the Board or the Graph opens the same right-hand drawer: what the ticket is, what it waits on, what it unblocks, its documents, and its text rendered as Markdown (not raw source). A document opens in the same drawer with a way back. Ryan: "getting some markdown rendering would be nice too".

## Read first
AGENTS.md; `docket show docket-dnc.9`; docs/specs/docket.md decisions 18, 22a, 22b, 25 and docs/specs/docket.design.md (drawer, states and copy); crates/docket-window (view.rs drawer code, navigation.rs, board.rs, graph.rs, control.rs, journal, input_tests.rs); docket-core doc and graph modules; `docket help ui`.

## Tickets
docket-dnc.9. Do not edit ticket files in this worktree. Report discovered work rather than creating tickets.

## Skills
- `tdd` at these seams: a pure Markdown-to-blocks function (source in, a list of typed blocks out); the drawer model (ticket in, sections out: waits on, unblocks, documents, question link); navigation table additions; pointer tests through GPUI dispatch as input_tests.rs does.
- `ui-patterns` for the states and copy; `ux-critique` on your own `docket ui shot` pictures before reporting.
- `verify-before-claiming`; `code-review` on your diff against e85003ec6cf92794140220e81db5375125c404e5: Standards, Spec, Risk (new dependency, navigation machine change).

## Decisions already made
- Markdown: parse with `pulldown-cmark` (check `cargo deny check` passes with it; deny.toml is protected, a needed change is a question) into your own block list, and render those blocks with GPUI elements in the window crate. Parsing and the block types may live in docket-core only if they carry no pixel sizes or colours. Required: headings (three sizes), paragraphs with bold, italic, inline code and links (shown styled; opening a link is out of scope unless it is a document of this ticket), bullet and numbered lists with nesting, task-list checkboxes (read-only, shown checked or not), fenced code blocks in the monospace font with horizontal scroll or wrap (state which), block quotes, tables (plain grid), horizontal rules. Front matter is never shown as text. Unknown constructs fall back to plain text, never an error.
- Drawer sections, top to bottom: id, title, status, type, priority, labels, dates; "Waiting on" (blockers, open ones first, each clickable to select that ticket); "Unblocks" (same); "Documents" (brief, report rounds, review, loop, evidence files found by docket-core's document lookup; each opens in the drawer); then the rendered text. A ticket with an open question shows a line linking to the Questions screen (the screen itself is docket-dnc.10; link navigation only).
- A document view has a "Back to <ticket id>" control and renders the same Markdown. History is one level: document back to its ticket.
- States and copy (exact strings are yours via `ui-patterns`, list them in the report): nothing selected, ticket has no text, document missing or unreadable, ticket removed while open.
- All new navigation goes through the docket-fsm table in navigation.rs, and so is logged by the journal and reachable by `docket ui send` (add `send` arguments for opening a document and going back; update help and the walking help test). No ad hoc state outside the machine.
- The drawer is the same component from Board and Graph. On a narrow window keep the existing behaviour (drawer replaces content).
- Follows the theme already in theme.rs; no new colours outside it. Pixel sizes stay in the window crate.
- The window still makes no writes.
- Use your own `docket ui shot` to look at what you built (wide and narrow, a long ticket, a ticket with a table and code, a document, each state). Put the pictures you judge representative under builds/docket-dnc.9/evidence/ in the main checkout path /home/rpmessner/dev/utils/docket/builds/docket-dnc.9/evidence/ only if they show docket's own tickets (this repo is public; no dotfiles or skills ticket text in pictures or fixtures).
- Protected: lint tables, guard/, scripts/, clippy.toml, deny.toml, rustfmt.toml.
- You are on a model pi has no catalogue entry for (gpt-6.3-astra): hand off early at a green point if you see context trouble.

## Scope and boundaries
crates/docket-window, docket-core (blocks, drawer model), docket-wire and docket-cli only for the new `send` arguments and help. Do not touch mod/. Launch only your own build's window in isolated state/config/runtime directories, drive it through `send`, close it by pid. Do not send to, capture or close the installed window Ryan has open; never `pkill -f`.

## Browser checks
None.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. A partial report must say partial.

## Done when
Acceptance boxes on the ticket hold except Ryan's own check; every required Markdown construct has a block test and appears in a shot; `scripts/gate.sh` passes; the report lists the copy for each state.

## Report back
At the standing-rules report path: what changed, the block types, state copy, shots (paths), ux-critique findings fixed and open, review findings, remaining work, commit SHA(s), final gate output. Then send the report path as specified above.
