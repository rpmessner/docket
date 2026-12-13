# Brief: docket-dnc.20 — interaction log: agents can see and drive the window

## Standing rules
- You are a build session. Your coordinator is the Claude Code session in Herdr terminal t1. Read `hc --skill` before driving terminals.
- Work only in /home/rpmessner/dev/utils/docket-eyes on feat/docket-dnc.20-interaction-log. One writer per worktree. Start no child agents.
- Never push, open a PR or merge. Commit policy: granular commits on this branch are authorized; the commit hooks must pass, never use --no-verify. The coordinator owns publication.
- This repo uses docket for ticket and document commands (see AGENTS.md). Never run foreman service verbs or start its units.
- Never stop or restart herdr-core or quit Herdr. Never interrupt or kill a terminal you did not start. Terminal removal belongs to the coordinator. Send only to your coordinator.
- If a safety hook refuses a command, do not work around it: report it to the coordinator. Tracked files are deleted with `git rm` (without --force); untracked files you created with `/usr/bin/rm`.
- A question for Ryan goes to the coordinator: `hc send t1 "[docket-dnc.20 question] <question, options and recommendation>"`. Then wait for the answer in your own terminal; do not guess on anything that changes what gets built. If delivery fails, retain the question and report the blocker; silence is not an answer.
- Write your report to /home/rpmessner/dev/utils/docket/builds/docket-dnc.20/report.md, not inside this worktree. Then run `hc send t1 "[docket-dnc.20 report] /home/rpmessner/dev/utils/docket/builds/docket-dnc.20/report.md"`. A failed send does not erase the report: retain its path for recovery.
- If the coordinator re-announces its address, use that address for subsequent questions and reports.

## Goal
An agent can read what Ryan did in the docket window, ask the running window what it shows (state and a picture), and send it the same events a click produces. Ryan's words: "facilities so that my interactions can be read by you and you can 'see' how the interactions are working; kind of like just analytics for agents".

## Read first
AGENTS.md; the ticket text in /home/rpmessner/dev/utils/docket/builds/docket-dnc.20/evidence/ticket.md (it is the specification; it is not on your branch yet, read it there); `docket help`; crates/docket-window (navigation.rs and its docket-fsm table, lib.rs, view.rs, board.rs, graph*), crates/docket-cli/src/catalog.rs and ui.rs, crates/docket-cli/tests/help.rs; docs/specs/docket.md decisions 5a, 22a, 22b.

## Tickets
docket-dnc.20. Do not edit ticket files in this worktree. Report discovered work rather than creating tickets.

## Skills
- `tdd` at these seams: the event record (a pure function from a transition or pointer summary to a log line); the command protocol (request in, reply out, without a display); the walking test over the navigation table; the CLI help test.
- `verify-before-claiming` before writing the report.
- `code-review` on your diff against 874c8aa0ff29a40f97974451a71e4428cf8cd477: Standards then Spec, plus Risk (a local socket, a file that grows, a new wire format). Fix Critical and Important findings, then re-run the gate.

## Decisions already made
- Log and socket are local only. Log: one JSON object per line under $XDG_STATE_HOME/docket/ (default ~/.local/state/docket/), rotated at a stated size. Socket: under $XDG_RUNTIME_DIR, mode 0600, one per running window; a second window must not break the first (state the rule you choose). Nothing in git, nothing sent off the machine.
- Record docket's own window only: transitions, targets (repo, ticket id, epic), click, scroll, zoom and drag-end summaries, window size, clicks that hit nothing, refused events, slow reloads or frames over a stated threshold. Never key text. Ticket ids and repo names are fine in the local log but must not appear in tracked test fixtures from private repos: use invented ids in tests.
- Commands: `docket ui state`, `docket ui shot <path>`, `docket ui events [--since] [--follow]`, `docket ui send <event> [args]`. `docket ui` alone still opens the window. With no window running each says so and exits non-zero. All four go in the catalog with full help; `docket --skill` gains a short section.
- `send` delivers events through the same docket-fsm step a click uses; it must not be able to do anything a click cannot. The window makes no writes to tickets through it.
- The record and protocol types live where both the window and the CLI can use them without the CLI pulling in GPUI: main now has (or will shortly have) a `window` cargo feature on docket-cli (PR #27, crates/docket-cli/Cargo.toml and ui.rs). Design so `state`, `events` and `send` work in a CLI-only build; put shared types in docket-core or a small new crate, never pixel sizes in core. Expect to merge origin/main once #27 lands; the coordinator will tell you.
- `shot`: the window renders itself to a PNG. If GPUI 0.3 cannot give you the frame, do not fall back to grim silently: send the options as a question.
- No new dependency without checking `cargo deny` (deny.toml is protected; a needed change is a question). Prefer std (UnixListener) and what is already in the lock file.
- Protected: lint tables, guard/, scripts/, clippy.toml, deny.toml, rustfmt.toml.
- Another window build (the drawer, docket-dnc.9) starts after you; keep changes to view code small and local.
- You are on a model pi has no catalogue entry for (gpt-6.3-astra): hand off early at a green point if you see context trouble.

## Scope and boundaries
crates/docket-window, crates/docket-cli, docket-core or one new small crate for shared types, README/AGENTS notes. Do not touch mod/. You may launch your own build's window to test (`(setsid nohup <binary> ui >/dev/null 2>&1 &)`), drive it only through your own `send`, and must close what you opened by pid. Do not send input to, capture, or close the window Ryan has open (the installed docket), and never `pkill -f`.

## Browser checks
None.

## Build loop
Send material blockers to the coordinator with `hc send`. Work until every done criterion holds. A partial report must say partial and list exactly what remains.

## Done when
Every acceptance box on the ticket holds except the last (the coordinator reading back Ryan's session); `scripts/gate.sh` passes; a transcript in the report of a real run: open your window, `send` a tour (board, graph, select a ticket, zoom, back), `state` after each, `shot` of board and graph, and the matching log lines.

## Report back
At the standing-rules report path: what changed, the wire format and log line shapes, the transcript, review findings, remaining work, commit SHA(s), final gate output. Then send the report path as specified above.
