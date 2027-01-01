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

- Ticket: docket-boo.16. Read it with `docket show docket-boo.16` in the main checkout: when Herdr or the forge can't be reached, Home's warnings fold into one line with Retry and a way to see each project's reason, so ticket rows stay on screen. The measurements behind it are in builds/docket-boo.9/report.md (round 2, outage case): with Herdr unavailable and forge reads refused, a Herdr notice, a pull-read notice and repeated recent-merge errors, each with its own Retry, filled Home on warm switches to all projects.
- Make two options, **A** and **B**, as a throwaway prototype on your branch. Show Home for all projects in that outage at 1600 × 1000 and in a narrow split (about 1276 × 692, the size of docket-boo.9's speed check), the folded warning opened to list each project's reason, and Home after Retry succeeds. The options should differ in a real way, for example one line above the lanes that opens in place, or the warning moved into the status strip under the tabs (`reader_status`) with a Details menu. Keep each notice's words and its Retry.
- Set up the scratch fixture as separate plain commands, one per tool call (mkdir -p -m 700, cp -r, git init), with no chaining, pipes, heredocs or redirection, and write config files with your file tool. The guard refuses compound setup commands.
- Pictures: in a private Sway session with made-up data, an unavailable Herdr socket and a forge stub that refuses reads, capture current main, A and B at the same sizes, theme and data, from the same normal build profile. Never capture a real window or real tickets. Save them as builds/docket-boo.16/design/{before,A,B}-<view>.png in the main checkout, one view per named change. Keep it to at most five named changes (the question allows 16 pictures in all).
- Write builds/docket-boo.16/design.md in the shape of builds/docket-euh.2/design.md: a short description of A and B, your pick and why, and a table with one row per change named `docket-boo.16/<name>` linking the before, A and B pictures. Then a ticket-checks table, including how the build will show rows appear as quickly as the Board in the outage case.
- Worktree: ~/dev/utils/docket-worktrees/docket-boo.16-design
- Branch: proto/docket-boo.16-outage-notices
- Main checkout: ~/dev/utils/docket
- Coordinator: Herdr terminal t109m. Write the report to builds/docket-boo.16/report.md and send `[docket-boo.16 report] <path>` when done.
- Running beside you: docket-boo.9 (Home replaces the Board, finishing), which removes the Board and changes how Home first draws. Picture today's main; your build will start after it merges.
