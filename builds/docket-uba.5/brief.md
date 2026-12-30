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

- Ticket: docket-uba.5. Read it with `docket show docket-uba.5` in the main checkout, its note, and step 5 of docs/specs/flow.md. On main 5847a003 you have:
  - saved columns (docket-uba.1);
  - the board, behind `DOCKET_SAVED_BOARD=1` (docket-uba.2);
  - starts and waits moving cards (docket-uba.3, `board_events.rs`);
  - review and close-out moving cards, with dependents clearing at close-out (docket-uba.4).
  
  This build adds the per-project switch: preview with `docket column preview`, the owner settles uncertain cases, then the project runs on the board, and Go, pause, hold as a state, First, `pickup.rs` and the old shown states in `ticket_state.rs` go away. Live runs, open questions and merge receipts keep their columns.
- The owner's instruction d40203ed9e16 is part of this build. Remove the "Planning you're doing in chat" state, test that an epic or planning map never gets its own card or shows as blocked or waiting on the owner, and check the board already does this. Don't patch the old Home page.
- This is high risk and one-way once a project's old fields are removed. Build the switch and the removal so that nothing switches automatically. Switching this repository is the owner's call after a preview: stop and send me the preview output and the uncertain cases as a question before anything is switched. Only one system may start work during a switch.
- Backlog to Ready stays owner-only (`column::permits_actor`).
- Worktree: ~/dev/utils/docket-worktrees/docket-uba.5-board-switch
- Branch: feat/docket-uba.5-board-switch
- Main checkout: ~/dev/utils/docket
- Coordinator: Herdr terminal t109m. Send me a short plan before deleting the old flow, then progress messages. Write the report to builds/docket-uba.5/report.md and send `[docket-uba.5 report] <path>` when done.
- Before you report, run `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` on Rust 1.101.0 with a new, empty private XDG_DATA_HOME. docket-4u1 is fixing the one known failure there, `owner_unfixable_picture_offers_send_back`. List each check command exactly as you ran it at your final head, and whether it passed, so I can record it with `docket pull record-gate`.
- Running beside you: docket-4u1 (the send-back test), docket-zly (Send answer on written cards), docket-jaj (agy coordinators), and docket-v33. v33 deletes the remote, pairing and signed approval code, and touches pull receipts and machines: expect conflicts with it. Use a private TMPDIR under /var/tmp. Merge main when I tell you it moved.

