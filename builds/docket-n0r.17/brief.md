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

- Ticket: docket-n0r.17 (`docket show docket-n0r.17` in the main checkout)
- Goal: the skipped-review recheck (`Store::review_skipped` in `crates/docket-core/src/pull/receipt/store.rs`) uses the ticket's effective approval rule, the same one `docket repo rules` uses, not the project's factory rule.
- Worktree: ~/dev/utils/docket-worktrees/docket-n0r.17-review-skip-rule
- Branch: fix/docket-n0r.17-review-skip-rule, from origin/main b186180b (includes #632, docket-n0r.7's ticket rules)
- Main checkout: ~/dev/utils/docket
- Coordinator: Herdr terminal t805
- The ticket names verify-merge as relevant: `.agents/skills/verify-merge` in the repo.
