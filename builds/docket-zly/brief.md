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

- Ticket: docket-zly. Read it with `docket show docket-zly` in the main checkout. Visual change is Specified with the owner's words on the ticket: no design round. A written-answer card shows Send answer dimmed from the start, with the existing disabled style and reason tooltip, and it lights up in the same spot once you type. Cards with their own buttons look the same as today. Skip "another machine's tab" in the ticket's Details: docket-tec removed machine tabs. Add the line to docs/specs/controls.md, and add the window test.
- Pictures: before (current main) and after at 972 x 595 and 1642 x 685, from a made-up scratch fixture in the normal build profile with the same data both times. Show the card empty (dimmed) and after typing (lit). Never capture the owner's real window or real tickets. Set up the scratch fixture as separate plain commands, one per tool call (mkdir -p -m 700, cp -r, git init), with no chaining, pipes, heredocs or redirection, and write config files with your file tool. The guard refuses compound setup commands.
- Worktree: ~/dev/utils/docket-worktrees/docket-zly-send-answer
- Branch: fix/docket-zly-send-answer
- Main checkout: ~/dev/utils/docket
- Coordinator: Herdr terminal t109m. Write the report to builds/docket-zly/report.md and send `[docket-zly report] <path>` when done.
- Before you report, run `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` on Rust 1.101.0 with a new, empty private XDG_DATA_HOME. The only known failure is `owner_unfixable_picture_offers_send_back`, which docket-4u1 is fixing. List each check command exactly as you ran it at your final head, and whether it passed.
- Running beside you: docket-uba.5 (board switch), docket-4u1 (send-back test), docket-jaj (agy coordinators; window footer), docket-v33 (deletes remote code). Use a private TMPDIR under /var/tmp. Merge main when I tell you it moved.

