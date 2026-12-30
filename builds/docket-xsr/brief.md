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

- Ticket: docket-xsr (`docket show docket-xsr` in the main checkout), with its checklist.
- Goal: `docket connect`, one connection between foreman and docket carrying six kinds of message, so no scripts sit between them.
- Spec: `docs/specs/foreman.md`, accepted by the owner in docket-q-b711fb46747610ed. It was uncommitted in the main checkout; it's copied into your worktree, so commit it with your first commit.
- Start with the message types, `docket connect --schema` (JSON Schema) and the recorded conversations. Foreman (Herdr t807, fm-2hj) builds its tests against a copy of those, so when a first version exists, even before `docket connect` works, tell me with `hc send t805 "[docket-xsr schema] <commit and paths>"` and carry on.
- Medium risk: it decides when work starts and carries merge approvals. Restarting either side must never start a ticket twice or lose an answer. Use docket's existing approval, blocker, pause and slot rules, moved behind this interface, not copied. The run's states go in `docket-fsm` as a table.
- Worktree: ~/dev/utils/docket-worktrees/docket-xsr-connect
- Branch: feat/docket-xsr-connect, from origin/main b186180b
- Main checkout: ~/dev/utils/docket
- Coordinator: Herdr terminal t805
