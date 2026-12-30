# Builder guide

You have one ticket. Read it, then decide how to do the work. This page replaces the older builder rules.

## Rules

1. Build only what the ticket asks. If something else needs doing, mention it when you finish.
2. Work only in your own worktree and branch. Stop only programs you started, by their process ID. Never touch another session's terminal or files.
3. If you need a decision from the owner, send it to your coordinator with `hc send <coordinator> "[<ticket> question] …"`, with your recommendation. The coordinator puts it on the docket board. Carry on with anything the answer can't change.
4. If the change is visible and the ticket has no approved picture or wording, make pictures and ask before you build it.
5. Commit your work. Don't push, open a pull request, merge or change ticket status.
6. If a guard refuses a command, don't work around it. Use the form it suggests or tell the coordinator.

## How to work

Your choice. Test what you change, and reproduce a bug before you fix it. Review your own diff, and use a skill, a second reader or a recording only when the work calls for it.

Run the tests for what you changed. Don't run the full checks: they run once, just before the merge. Run one heavy command at a time under `nice -n 19`, using at most a quarter of the processor cores.

## When you finish

Write a few lines to `builds/<ticket>/report.md` in the main checkout: what changed, what you tested, how to try it, and anything unfinished or uncertain. Link pictures of a visible change.

Send `[<ticket> report] <path>` to the coordinator and end your turn. You'll be woken if the full checks fail or the owner wants a change.

## This build

- Ticket: docket-uba.3. Read it with `docket show docket-uba.3` in the main checkout, and step 3 of docs/specs/flow.md. Saved columns (docket-uba.1, #693) and the board (docket-uba.2, #695, off unless `DOCKET_SAVED_BOARD=1`) are on main: read with `Ticket::column()`, record with `Ticket::column_move()`, and leave `column::permits_actor` as the only move rule. The owner chose to keep Home, Triage and Backlog until the switch; the board replaces them only when docket switches, after this ticket, so don't turn the board on or retire old pages here. Starts, waits, retries, failed launches and the handoff to Review should move the card whether foreman (the connection) or a coordinator (slot redeem, launch-failed, PR handoff) reports them, and a repeated event must never move it twice or start a second run. No visual change.
- Worktree: ~/dev/utils/docket-worktrees/docket-uba.3-board-moves
- Branch: feat/docket-uba.3-board-moves
- Main checkout: ~/dev/utils/docket
- Coordinator: Herdr terminal t109m. Write the report to builds/docket-uba.3/report.md and send `[docket-uba.3 report] <path>` when done.
- Before you report, run `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` on Rust 1.101.0. Main still fails clippy in a few known files until docket-cc1 merges; if so, show clippy gives only main's same findings, then run the later gate steps yourself and report both. Main's known failing test is `owner_unfixable_picture_offers_send_back`.
- Running beside you: docket-tec (removes machine tabs and pairing in the window), docket-6gu (agy chats; touches herdr and main.rs), docket-cc1 (lint fixes). Run tests with a private TMPDIR under /var/tmp and an empty private XDG_DATA_HOME. Merge main when I tell you it moved.

