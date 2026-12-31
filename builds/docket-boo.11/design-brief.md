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

- Ticket: docket-boo.11. Read it with `docket show docket-boo.11` in the main checkout, including its Notes (the agreed check-start event row and how it matches a gate result). A ticket being tested says "Tests running" on Home, and for how long. A start with no result after 45 minutes makes it Stuck; review with nothing recorded for 2 hours is Stuck, but not while a pass runs. Records without start lines still say "In review". Spec: docs/specs/home.md and docs/specs/home.design.md; approved layout B. Main now has docket-boo.10's status line on Home cards ("Fix round 3 · 4 h", "Building · 2 min"): use it as the starting point.
- Make two options, **A** and **B**, as a throwaway prototype on your branch, that differ in a real way. For example: "Tests running · 12 min" on the card's existing status line, versus the status line plus a small progress cue (a pulse dot or bar) that is not a button. Show a Finishing up card with tests running, one In review with no start line, and one that went Stuck after 45 minutes.
- Set up the scratch fixture as separate plain commands, one per tool call (mkdir -p -m 700, cp -r, git init), with no chaining, pipes, heredocs or redirection, and write config files with your file tool. The guard refuses compound setup commands.
- Pictures: in a private Sway session with made-up data and an isolated Herdr and forge stub, capture current main, A and B at the same size, theme and data, from the same normal build profile. Never capture a real window or real tickets. Wide and narrow (review desk open). Save as builds/docket-boo.11/design/{before,A,B}-<view>.png in the main checkout. At most three named changes.
- Write builds/docket-boo.11/design.md in the shape of builds/docket-boo.18/design.md: A and B, your pick and why, a table with one row per change named `docket-boo.11/<name>`, then a ticket-checks table covering the three checks in the ticket.
- Worktree: ~/dev/utils/docket-worktrees/docket-boo.11-design
- Branch: proto/docket-boo.11-tests-running
- Main checkout: ~/dev/utils/docket
- Coordinator: Herdr terminal t109m. Write the report to builds/docket-boo.11/report.md and send `[docket-boo.11 report] <path>` when done.
- Running beside you: docket-boo.17 (narrow Home lanes) and docket-boo.18 (Copy number tooltip), both in Home. Picture today's main.
