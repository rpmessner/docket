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

Ticket: docket-uba.11 (`docket show docket-uba.11` in `~/dev/utils/docket`), "Foreman can save records, install and close a ticket without a coordinator". Its body is the spec: Touches, Leaves alone and How to check.

- Worktree `~/dev/utils/docket-worktrees/docket-uba.11-foreman-close`, branch `feat/docket-uba.11-foreman-close`, from origin/main 56536123.
- Related: foreman ticket fm-2hj. Read `docs/specs/foreman.md`, the `docket connect` code, `docket pull record-gate`, the `records_only` and `type_prototyping` rules in the merge guard path, and the project type settings first.
- Field names: before you build on any new field on the connect messages, propose the names to the coordinator (`[docket-uba.11 question] …`). The coordinator agrees them with foreman's coordinator. Carry on with anything the names don't change.
- Risk is high: this decides what merges without the owner. Approval without the owner only when the existing rules already allow it (`records_only`, or a project type that needs no owner approval with all named checks passed at the exact commit). Protected paths and one-way changes still wait for the owner. A records-only merge must not void the approval of any open pull request. Test each refusal as well as each approval.
- Running siblings, all on shared files: docket-uba.7 (board-only move; removes old commands, declares contract v5, ports connect tests; branch `feat/docket-uba.7-board-only`) and docket-uba.10 (set-aside and sent-back answers, coordinator notice suppression on the same connect messages; branch `feat/docket-uba.10-foreman-answers`). Keep your diff narrow so the merges are easy.
- No visual change.

Done when: every How to check item has a test or a recorded conversation; `nice -n 19 env CARGO_BUILD_JOBS=4 cargo test -p docket-core` and the tests for the crates you changed pass; `cargo clippy --workspace --all-targets -- -D warnings` passes; `docs/specs/foreman.md`, the schema and recorded conversations cover each case.
