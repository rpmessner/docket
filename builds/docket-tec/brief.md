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

## This round

Your branch is published as PR #696 at 5980fdae. Main moved to 78556ec4 (#697, docket-uba.3), which also changes `crates/docket-cli/src/catalog.rs` and `write.rs`. Merge origin/main into your branch, resolve any conflict keeping both changes, rerun the tests you ran before, and retake the four pictures (before from current main 78556ec4, after from your merged head) with the same fixture, sizes and file names in builds/docket-tec/evidence/. Commit; don't push. Report as before.

## This build

- Ticket: docket-tec. Read it with `docket show docket-tec` in the main checkout. Visual change is Specified with the owner's words on the ticket: no design round. docket-wt0 (#692) has merged, so its Local count is on main; keep the count of what needs you visible for this machine. Remove only the window's machine tabs, the pairing sheet, "Pair windows" on pull request cards and `docket ui --machine`; deleting the code underneath is a later ticket. A window last left on another machine's tab must open normally here. Pictures: before (current main) and after at 972 x 595 and 1642 x 685, from a made-up scratch fixture in the normal build profile with the same data both times. Never capture the owner's real window or real tickets. Set up the scratch fixture as separate plain commands, one per tool call (mkdir -p -m 700, cp -r, git init), with no chaining, pipes, heredocs or redirection, and write config files with your file tool. The guard refuses compound setup commands.
- Worktree: ~/dev/utils/docket-worktrees/docket-tec-drop-machine-tabs
- Branch: feat/docket-tec-drop-machine-tabs
- Main checkout: ~/dev/utils/docket
- Coordinator: Herdr terminal t109m. Write the report to builds/docket-tec/report.md and send `[docket-tec report] <path>` when done.
- Before you report, run `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` on Rust 1.101.0. Main still fails clippy in a few known files until docket-cc1 merges; if so, show clippy gives only main's same findings, then run the later gate steps yourself and report both. Main's known failing test is `owner_unfixable_picture_offers_send_back`.
- Running beside you: docket-uba.3 (board moves on build events), docket-6gu (agy chats; touches window connection start and model defaults view), docket-cc1 (lint fixes). Run tests with a private TMPDIR under /var/tmp and an empty private XDG_DATA_HOME. Merge main when I tell you it moved.

