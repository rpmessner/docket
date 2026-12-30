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

- Ticket: docket-jaj. Read it with `docket show docket-jaj` in the main checkout. This is a **design round only**: the ticket is a visual change with no approved picture, so build nothing yet. docket-6gu (#694, agy chats) is merged on main 793404a4, so the chat half exists; this ticket is the coordinator half. Make before/after pictures of what changes in the window (the model settings' coordinator choices with agy listed, and anything else the coordinator half shows), from a made-up scratch fixture in the normal build profile with the same data both times, at 972 x 595 and 1642 x 685. Never capture the owner's real window or real tickets. If there is a real choice to make (for example how the coordinator agy option is labelled, or where guard status shows), make two or three options with your recommendation. Send me `[docket-jaj question] <path to a short page with the pictures and options>`, then end your turn; I file it for the owner and wake you with the answer.
- Set up the scratch fixture as separate plain commands, one per tool call (mkdir -p -m 700, cp -r, git init), with no chaining, pipes, heredocs or redirection, and write config files with your file tool. The guard refuses compound setup commands.
- Worktree: ~/dev/utils/docket-worktrees/docket-jaj-agy-coordinator
- Branch: feat/docket-jaj-agy-coordinator
- Main checkout: ~/dev/utils/docket
- Coordinator: Herdr terminal t109m.
- Running beside you: docket-uba.3 (board moves on build events), docket-tec (removes machine tabs and pairing), docket-cc1 (lint fixes). Use a private TMPDIR under /var/tmp and an empty private XDG_DATA_HOME.

