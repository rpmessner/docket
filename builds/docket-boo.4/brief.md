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

- Ticket: docket-boo.4. Read it with `docket show docket-boo.4` in the main checkout.
- Design: the owner picked **B: an aligned status column** in docket-q-c52a15737525bd50. Read builds/docket-boo.4/design.md in the main checkout: build that option's changes exactly as pictured, and nothing from the other option. Add a narrow-pane fallback: when the pane is too narrow for the column, the status goes back under the title. Picture it at a narrow width too.
- Prototype for reference only: ~/dev/utils/docket-worktrees/docket-boo.4-list-words at 56415aca. Read it to see how the pictures were made; don't merge or cherry-pick it. Build properly from main.
- Pictures: for every change in the picked option, capture before (current main) and after (your head) at the same size, theme and made-up data, in a private Sway session. Never capture the owner's real window or real tickets. Put the PNGs in the main checkout under builds/docket-boo.4/evidence/ with distinct names, and write builds/docket-boo.4/evidence/manifest.json, e.g. [{"change":"docket-boo.4/<name>","before":"x-before.png","after":"x-after.png"}], with one entry per change name in design.md. Put a `Captured: <full base> <full head>` line in your report.
- Worktree: ~/dev/utils/docket-worktrees/docket-boo.4-status-column
- Branch: feat/docket-boo.4-status-column
- Main checkout: ~/dev/utils/docket
- Coordinator: Herdr terminal t805. Send `[docket-boo.4 report] <path>` when done.
- Before you report, run `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` (clippy with -D warnings, fmt, tests).
- Running beside you, all window changes: docket-boo.4 (status column), docket-boo.5 (Home card lanes), docket-euh.2 (links and folds), docket-euh.3 (approval row menu), docket-8xg.2 (Do first). Expect conflicts in shared window code; keep to your own ticket.
