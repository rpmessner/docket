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

- Ticket: docket-wt0. Read it with `docket show docket-wt0` in the main checkout, including Details: the Local and project counts count only questions shown in All decisions, not ones set aside with Not now. Check every caller of `waiting` in crates/docket-window/src/questions.rs before changing it, and keep "this ticket still has an unanswered question" working. The number changes but nothing new is drawn, so no design round; capture before and after of the Local tab with one set-aside question from a made-up scratch fixture as evidence.
- Worktree: ~/dev/utils/docket-worktrees/docket-wt0-local-count
- Branch: feat/docket-wt0-local-count
- Main checkout: ~/dev/utils/docket
- Coordinator: Herdr terminal t109m. Write the report to builds/docket-wt0/report.md and send `[docket-wt0 report] <path>` when done.
- Before you report, run `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` on Rust 1.101.0. Main still fails clippy in a few known files until docket-cc1 merges; if so, show clippy gives only main's same findings, then run the later gate steps yourself and report both.
- Running beside you: docket-boo.11 and docket-boo.18 (Home), docket-e2w (ending foreman runs), docket-uba.1 (saved ticket column), docket-cc1 (lint fixes). Run tests with a private TMPDIR and an empty private XDG_DATA_HOME. Merge main when I tell you it moved.
