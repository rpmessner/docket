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

- Ticket: docket-v33. Read it with `docket show docket-v33` in the main checkout. docket-tec (#696) already removed the window's machine tabs and pairing sheet; this deletes the code underneath: `docket-window/src/machines*` and `pairing*`, `docket-core/src/pull/signed*`, `docket-core/src/remote*`, and their `docket-cli` commands and tests. Check each caller before deleting. The ordinary Approve and the merge guard's exact-commit check must not change, and saved pairing files on disk are left where they are and ignored. Herdr's own machine list, terminals on other machines and messages between coordinators stay. Keep the Needs you count in the top bar working. I've asked the skills coordinator whether anything there calls the remote commands; I'll forward the answer. Update the skill text and README where they mention other machines or pairing. No visual change, but check the window still opens and Needs you works in a scratch session with made-up data (never the owner's real window).
- Set up any scratch fixture as separate plain commands, one per tool call (mkdir -p -m 700, cp -r, git init), with no chaining, pipes, heredocs or redirection, and write config files with your file tool. The guard refuses compound setup commands.
- Worktree: ~/dev/utils/docket-worktrees/docket-v33-delete-remote
- Branch: feat/docket-v33-delete-remote
- Main checkout: ~/dev/utils/docket
- Coordinator: Herdr terminal t109m. Write the report to builds/docket-v33/report.md and send `[docket-v33 report] <path>` when done.
- Before you report, run `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` on Rust 1.101.0. Main's gate is clean as of 4991b79b except `owner_unfixable_picture_offers_send_back` with an empty data folder.
- Running beside you: docket-uba.4 (review and close-out on the board; pull receipts, connect actions), docket-jaj (agy coordinators; model settings, herdr, window footer). Use a private TMPDIR under /var/tmp and an empty private XDG_DATA_HOME. Merge main when I tell you it moved.

