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

- Ticket: docket-euh.7. Read it with `docket show docket-euh.7` in the main checkout. Its parent epic docket-euh explains the workflow-script deletion.
- Goal: what the ticket asks: drop the Dispatch launcher from docket's consumer contract and install preflight, keep the guard hook, update the README.
- Contract: the README's released-contract rule applies, because v3 is released (#659). Say in your report whether this is a new contract version and exactly what changed in the contract files.
- Merge timing: the coordinator merges this only after skills' launcher deletion PR merges. That's not your concern; build and test it now.
- Worktree: ~/dev/utils/docket-worktrees/docket-euh.7-drop-launcher
- Branch: feat/docket-euh.7-drop-launcher
- Main checkout: ~/dev/utils/docket
- Coordinator: Herdr terminal t805. Send `[docket-euh.7 report] <path>` when done.
- Before you report, run `nice -n 19 env CARGO_BUILD_JOBS=3 scripts/gate.sh`, which includes clippy with `-D warnings`, fmt and the install script tests.
- Running beside you: docket-8xg.2 is in a design round (start order). Keep to your own ticket.
