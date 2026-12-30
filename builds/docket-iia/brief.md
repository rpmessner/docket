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

- Ticket: docket-iia. Read it with `docket show docket-iia` in the main checkout, including the owner's words in Why now. This is a **written decision, no code**: one plain kanban flow where every ticket is in one visible column and the column is the whole truth, with no Go decisions, no hidden approvals, pauses or holds behind it, and every ticket starting in Backlog.
- Write the proposal as `docs/specs/flow.md`. Give the columns, what moves a card between them (who or what does it), what epics do, and which moves project settings control. Map each piece that exists today (the ticket's Details list: Go marks direct and inherited, pauses, the nine hold kinds, blockers, design pick, questions, steps and pull requests, slot queue and grant, First list, priority, project order, the 14 pickup values in `docket-core/src/pickup.rs` and the 7 shown states in `docket-core/src/ticket_state.rs`) to where it goes in the new flow: a column, a card badge, a setting, or removed. Read docs/specs/home.md, triage.md, project-settings.md and foreman.md for what each does now.
- End with the build tickets the flow would need, as a short list (title and one line each). Don't file them: the owner accepts the flow first.
- Keep it short and plain: the owner should be able to say where any ticket is and what moves it next from its column alone. Use the repo's `writing-for-people` style; no tables wider than four columns.
- Worktree: ~/dev/utils/docket-worktrees/docket-iia-plain-flow
- Branch: feat/docket-iia-plain-flow
- Main checkout: ~/dev/utils/docket
- Coordinator: Herdr terminal t109m. Write the report to builds/docket-iia/report.md and send `[docket-iia report] <path>` when done.
- Before you report, run `docket check` and `git diff --check`. No Rust changes, so no gate.
- Running beside you: docket-cc1 (lint fixes) and docket-boo.11 (Tests running on Home). Foreman's docket-b0g run is left open; don't touch it.
