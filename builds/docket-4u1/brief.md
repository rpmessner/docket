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

- Ticket: docket-4u1. Read it with `docket show docket-4u1` in the main checkout. Reproduce first: run `owner_unfixable_picture_offers_send_back` (crates/docket-window/src/input_tests/pull_buttons.rs) with a new, empty private XDG_DATA_HOME and TMPDIR under /var/tmp. It fails at `assert!(saved.is_some())`. Find whether the bug is in the test (for example reading before the save finishes, or a different data folder) or in the send-back save (`crates/docket-core/src/pull/sent_back.rs`, for example a missing folder), and fix the real cause. The test must still fail if the Send back click stops saving. Don't change what Send back does for the owner. No visual change.
- Worktree: ~/dev/utils/docket-worktrees/docket-4u1-send-back-test
- Branch: fix/docket-4u1-send-back-test
- Main checkout: ~/dev/utils/docket
- Coordinator: Herdr terminal t109m. Write the report to builds/docket-4u1/report.md and send `[docket-4u1 report] <path>` when done.
- Before you report, run `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` on Rust 1.101.0 with a new, empty private XDG_DATA_HOME. It must pass in full. In your report, list each check command exactly as you ran it at your final head and whether it passed, so I can record it with `docket pull record-gate`.
- Running beside you: docket-jaj (agy coordinators), docket-v33 (deletes remote, pairing and signed approval code, including pull receipts), docket-uba.5 (switch to the board). Merge main when I tell you it moved.

