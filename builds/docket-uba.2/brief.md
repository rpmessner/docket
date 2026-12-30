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

- Ticket: docket-uba.2. Read it with `docket show docket-uba.2` in the main checkout, and the accepted flow in docs/specs/flow.md. The owner made this board the centre of epic docket-uba: one page replaces Home, Triage and the Backlog tab; every ticket is one card in one column; moving a card (drag or keyboard) is how its state changes, with no separate approval, pause or First control; List and Graph show the same columns. Visual change is Specified (the owner's words are on the ticket): no design round. Layout is mockup A at ~/.cache/owner-chat/board-mockups/index.html?v=A (shots/a-small.png, a-mid.png): at 972 x 595 all active columns side by side, Backlog and Done fold to strips that open on a click, the page never scrolls (only a long column does), and the Review desk opens over the board. Your branch starts from docket-uba.1's commit a4ba147e merged with main: read columns with `Ticket::column()` and record moves with `Ticket::column_move()`; who may move Backlog to Ready is `column::permits_actor` (owner only for now), so don't add your own rule. docket-uba.1 is still finishing its preview and gate; I'll tell you when it changes, and merge its branch when I say. Keep the Tests running status from #690 (docket-boo.11) on the board's cards. Pictures: before (current main Home) and after at 972 x 595 and 1642 x 685, plus drag and keyboard moves and the desk open, from a made-up scratch fixture in the normal build profile. Never capture the owner's real window or real tickets. Send me a progress message with a first 972 x 595 picture as soon as the layout renders, before polishing.
- Worktree: ~/dev/utils/docket-worktrees/docket-uba.2-board
- Branch: feat/docket-uba.2-board
- Main checkout: ~/dev/utils/docket
- Coordinator: Herdr terminal t109m. Write the report to builds/docket-uba.2/report.md and send `[docket-uba.2 report] <path>` when done.
- Before you report, run `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` on Rust 1.101.0. Main still fails clippy in a few known files until docket-cc1 merges; if so, show clippy gives only main's same findings, then run the later gate steps yourself and report both.
- Running beside you: docket-uba.1 (saved column; your base), docket-wt0 (Local count, touches questions and machines view), docket-6gu (agy chats), docket-e2w (ending foreman runs), docket-cc1 (lint fixes). Run tests with a private TMPDIR and an empty private XDG_DATA_HOME. Merge main when I tell you it moved.
