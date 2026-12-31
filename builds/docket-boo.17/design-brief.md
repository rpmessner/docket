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

- Ticket: docket-boo.17. Read it with `docket show docket-boo.17` in the main checkout: in a narrow window, Home shows real tickets in the first screen. Empty lanes take less room, and On deck lists approved tickets even while Herdr is down. The cause is in builds/docket-boo.16/report.md and its evidence/extra diagnostic pictures: at 1276 × 692 with Herdr and the forge down, Home stacked empty Building and Finishing up boxes, On deck on "Working out the order…", and Blocked's rows below the fold, while the Board listed Ready tickets. Spec: docs/specs/home.md and docs/specs/home.design.md. Home is on main (#680).
- Make two options, **A** and **B**, as a throwaway prototype on your branch. Show narrow Home for all projects in the outage with eight projects, the same with services up, and a wide window to show it is unchanged. The options should differ in a real way, for example empty lanes collapsed into one summary line ("Nothing building or finishing up") versus empty lanes kept as short single-line boxes; and On deck listing approved tickets in project order with a note that the start order waits for Herdr.
- Set up the scratch fixture as separate plain commands, one per tool call (mkdir -p -m 700, cp -r, git init), with no chaining, pipes, heredocs or redirection, and write config files with your file tool. The guard refuses compound setup commands.
- Pictures: in a private Sway session with made-up data, an unavailable Herdr socket and a forge stub that refuses reads (and a working setup for the services-up view), capture current main, A and B at the same sizes, theme and data, from the same normal build profile. Never capture a real window or real tickets. Save them as builds/docket-boo.17/design/{before,A,B}-<view>.png in the main checkout, one view per named change. Keep it to at most five named changes (the question allows 16 pictures in all).
- Write builds/docket-boo.17/design.md in the shape of builds/docket-euh.2/design.md: a short description of A and B, your pick and why, and a table with one row per change named `docket-boo.17/<name>` linking the before, A and B pictures. Then a ticket-checks table.
- Worktree: ~/dev/utils/docket-worktrees/docket-boo.17-design
- Branch: proto/docket-boo.17-narrow-home
- Main checkout: ~/dev/utils/docket
- Coordinator: Herdr terminal t109m. Write the report to builds/docket-boo.17/report.md and send `[docket-boo.17 report] <path>` when done.
- Running beside you: docket-boo.16 (Home's folded outage warning, finishing), docket-boo.10 (time in stage on cards) and docket-boo.12 (holds that wait for a machine), all in Home. Picture today's main.
