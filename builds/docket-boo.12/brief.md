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

- Ticket: docket-boo.12. Read it with `docket show docket-boo.12` in the main checkout: a hold can wait for a named machine (for example a Mac), and Home groups it under dates and machines with the machine's name. Spec: docs/specs/home.md and docs/specs/home.design.md (decisions 16 and 21). Do all three Details checks: a hold names a machine docket knows and refuses one it doesn't; an older docket reading such a hold still shows the ticket as held (keep the record backward-compatible); a public project never gets a private machine or project name from this. Existing holds keep their text under "Other reasons". Add the new `waits_on` form to `docket contract --json` and the `docket hold` help.
- Not a visual change: it fills a row in a group Home already draws, so no pictures are needed. In your report, include a picture of Home's held group with one machine hold from a private Sway session with made-up data, as a check only.
- Worktree: ~/dev/utils/docket-worktrees/docket-boo.12-machine-hold
- Branch: feat/docket-boo.12-machine-hold
- Main checkout: ~/dev/utils/docket
- Coordinator: Herdr terminal t109m. Write the report to builds/docket-boo.12/report.md and send `[docket-boo.12 report] <path>` when done.
- Before you report, run `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` on Rust 1.101.0. Until docket-cc1 merges, main fails clippy in a few known files; if so, show clippy gives only main's same findings, then run the later gate steps yourself and report both.
- Running beside you: docket-cc1 (main's Rust 1.101 lint fixes), docket-boo.16 (Home's outage warning) and docket-boo.10 (time in stage on cards, design round). Keep to your ticket.
