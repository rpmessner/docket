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

- Ticket: docket-46v. Read it with `docket show docket-46v` in the main checkout. It's docs only, no pictures.
- The shared coordinator guide is ~/dev/utils/skills/skills/dispatch/SKILL.md (with builder.md beside it); compare against origin/main of ~/dev/utils/skills, which no longer has launch.py, closeout.py or the factory checks.
- The uncommitted edit the ticket mentions is saved at ~/dev/utils/docket/builds/docket-46v/uncommitted-coordinator.patch. Read it, keep only what is still true and special to docket, and fold that into your edit. Don't apply it to the main checkout.
- Check every command you leave in the guide exists (`<command> --help`).
- Worktree: ~/dev/utils/docket-worktrees/docket-46v-coordinator-guide
- Branch: docs/docket-46v-coordinator-guide
- Main checkout: ~/dev/utils/docket
- Coordinator: Herdr terminal t109m. Send `[docket-46v report] <path>` when done.
- Before you report, run `docket check` and `git diff --check`. The full gate isn't needed for a docs-only change unless you touch code.
