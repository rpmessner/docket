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

- Ticket: docket-m5b. Read it with `docket show docket-m5b` in the main checkout: when foreman holds a ticket's run, only foreman gets "Slot granted" and "[docket pull] Approved" for it; the coordinator gets them otherwise, and is told if foreman disconnects or refuses a ticket before starting it. Trace the cause first (the ticket names notice.rs, capacity.rs and connect.rs, and the fm-2hj note's finding 2), say it in the report, then fix it with tests for both messages with and without foreman holding the run, and for the disconnect/refuse case. Read docs/specs/foreman.md and keep the spec in step if the rule isn't written there. Nothing visible, so no pictures.
- Worktree: ~/dev/utils/docket-worktrees/docket-m5b-foreman-notices
- Branch: feat/docket-m5b-foreman-notices
- Main checkout: ~/dev/utils/docket
- Coordinator: Herdr terminal t109m. Write the report to builds/docket-m5b/report.md and send `[docket-m5b report] <path>` when done.
- Before you report, run `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` on Rust 1.101.0. Main still fails clippy in a few known files until docket-cc1 merges; if so, show clippy gives only main's same findings, then run the later gate steps yourself and report both.
- Running beside you: docket-cc1 (lint fixes, including `connect.rs`'s stdin reader), and docket-boo.11, docket-boo.17, docket-boo.18 and docket-boo.19 (window code). Keep to notices; merge main when I tell you it moved.
