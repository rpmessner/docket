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

- Ticket: docket-cc1. Read it with `docket show docket-cc1` in the main checkout: make main pass clippy on Rust 1.101.0 (the machine's current stable). The seven errors are five "items after a test module" and two "pinning a value with Box::pin when local pinning suffices", in crates/docket-core (config.rs, herdr.rs, slots/history.rs) and crates/docket-window (backlog.rs, menu/popup.rs, pulls/images/queue.rs). Fix them in the code: move the items above the test module, and pin locally. Don't silence the lints and don't pin the toolchain. No behavior change and nothing visible, so no pictures.
- Worktree: ~/dev/utils/docket-worktrees/docket-cc1-rust-1101-lints
- Branch: fix/docket-cc1-rust-1101-lints
- Main checkout: ~/dev/utils/docket
- Coordinator: Herdr terminal t109m. Write the report to builds/docket-cc1/report.md and send `[docket-cc1 report] <path>` when done.
- Before you report, run `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` on Rust 1.101.0; it must pass in full.
- Running beside you: docket-boo.9, docket-boo.16 and docket-8xg.8, all waiting on this fix for a clean lint check. Keep the change small.
