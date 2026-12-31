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

This is a **design round**, not a build. Build nothing for merge.

- Ticket: docket-boo.18. Read it with `docket show docket-boo.18` in the main checkout: hovering a ticket number on a Home card shows "Copy number" drawn under the next lane, so part of the "Finishing up" heading shows through. The attached picture is main at 69088bbd.
- First find the cause (layering of the hover tooltip relative to sibling lanes) and say it in design.md. Then make two options, **A** and **B**, as a throwaway prototype on your branch, that differ in a real way. For example: the tooltip drawn above everything in the window at the same place, versus placed so it stays inside its own lane (below or left of the number). Words and when it appears stay the same.
- Set up the scratch fixture as separate plain commands, one per tool call (mkdir -p -m 700, cp -r, git init), with no chaining, pipes, heredocs or redirection, and write config files with your file tool. The guard refuses compound setup commands.
- Pictures: in a private Sway session with made-up data and an isolated Herdr and forge stub, capture current main, A and B at the same size, theme and data, from the same normal build profile. Never capture a real window or real tickets. Show the hover on the right-most card of a lane next to another lane, wide and narrow (review desk open). Save as builds/docket-boo.18/design/{before,A,B}-<view>.png in the main checkout. At most three named changes.
- Write builds/docket-boo.18/design.md in the shape of builds/docket-boo.17/design.md: the cause, A and B, your pick and why, a table with one row per change named `docket-boo.18/<name>`, then a ticket-checks table. Say whether other tooltips in the window share the cause.
- Worktree: ~/dev/utils/docket-worktrees/docket-boo.18-design
- Branch: proto/docket-boo.18-tooltip
- Main checkout: ~/dev/utils/docket
- Coordinator: Herdr terminal t109m. Write the report to builds/docket-boo.18/report.md and send `[docket-boo.18 report] <path>` when done.
- Running beside you: docket-boo.10 (time in stage on Home cards), docket-boo.16 (outage warning), docket-boo.17 (narrow Home lanes) and docket-boo.19 (Close epic confirmation), all in Home. Picture today's main.
