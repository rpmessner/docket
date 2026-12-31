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

- Ticket: docket-boo.8. Read it with `docket show docket-boo.8` in the main checkout: another machine's tab shows Home from that machine's own records. Spec: docs/specs/home.md and docs/specs/home.design.md (decision 32 and the last row under "What the page says"). Home's lanes merged in #663 and its epics table in #672; another machine's tab got its quieter controls in #670. Build on them.
- Make two options, **A** and **B**, as a throwaway prototype on your branch. Show: the remote Home (its builds, its own start order, no actions it can't do); out of contact (the last page, its age, no actions); and an older docket there ("NAME's docket is older and can't show Home yet", with its other tabs still working). The two options should differ in a real way, for example where the age and the older-docket notice sit (a box in the page, or a strip under the tabs). Docket-8xg.5's owner pick for the same question on Triage was a status strip under the tabs; show one option that matches it. Keep the Board on that tab; this ticket adds Home beside it. Commit the prototype locally; it is reference only.
- Set up the scratch fixture as separate plain commands, one per tool call (mkdir -p -m 700, cp -r, git init), with no chaining, pipes, heredocs or redirection, and write config files with your file tool. The guard refuses compound setup commands.
- Pictures: in a private Sway session with a made-up second machine and made-up data, isolated Herdr and a stub forge, capture current main, A and B at the same size, theme and data, from the same normal build profile. Never capture a real window, a real machine or real tickets. Save them as builds/docket-boo.8/design/{before,A,B}-<view>.png in the main checkout, one view per named change. Keep it to at most five named changes (the question allows 16 pictures in all).
- Write builds/docket-boo.8/design.md in the shape of builds/docket-euh.2/design.md: a short description of A and B, your pick and why, and a table with one row per change named `docket-boo.8/<name>` linking the before, A and B pictures. Then a ticket-checks table.
- Worktree: ~/dev/utils/docket-worktrees/docket-boo.8-design
- Branch: proto/docket-boo.8-design
- Main checkout: ~/dev/utils/docket
- Coordinator: Herdr terminal t109m. Write the report to builds/docket-boo.8/report.md and send `[docket-boo.8 report] <path>` when done.
- Running beside you: docket-boo.7 (one epic on Home, design round), docket-8xg.4 and docket-8xg.5 (Triage builds; 8xg.5 is Triage on another machine's tab).
