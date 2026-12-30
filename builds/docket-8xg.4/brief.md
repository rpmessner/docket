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

- Ticket: docket-8xg.4. Read it with `docket show docket-8xg.4` in the main checkout.
- Design: the owner picked **A: tickets inside the card** in docket-q-9590b87cf3e58aad. Read builds/docket-8xg.4/design.md in the main checkout: build that option's changes exactly as pictured, and nothing from the other option. Keep the opened ticket list bounded so a long epic does not push the rest of its column far down, as design.md says. Real save and rollback, Escape cancelling a drag, keyboard traversal, and All projects plus one project are all in the ticket checks.
- Prototype for reference only: ~/dev/utils/docket-worktrees/docket-8xg.4-design at d0878115 (branch proto/docket-8xg.4-design). Read it to see how the pictures were made; don't merge or cherry-pick it. Build properly from main, using the shared control kit (`kit.rs`) and the ⋯ menu that main's check requires.
- Set up the scratch fixture as separate plain commands, one per tool call (mkdir -p -m 700, cp -r, git init), with no chaining, pipes, heredocs or redirection, and write config files with your file tool. The guard refuses compound setup commands.
- Pictures: for every change in the picked option, capture before (current main) and after (your head) at the same size, theme and made-up data, in a private Sway session. Capture both sides from the same normal build profile (not a test-profile binary), against the same isolated Herdr and forge endpoint. Never capture the owner's real window or real tickets. Put the PNGs in the main checkout under builds/docket-8xg.4/evidence/ with distinct names (not the design file names), and write builds/docket-8xg.4/evidence/manifest.json, e.g. [{"change":"docket-8xg.4/<name>","before":"x-before.png","after":"x-after.png"}], with one entry per change name in the picked option. Put other states under "extra". Put a `Captured: <full base> <full head>` line in your report, with base = `git rev-parse origin/main` after a fresh fetch.
- Worktree: ~/dev/utils/docket-worktrees/docket-8xg.4-triage-drag
- Branch: feat/docket-8xg.4-triage-drag
- Main checkout: ~/dev/utils/docket
- Coordinator: Herdr terminal t109m. Send `[docket-8xg.4 report] <path>` when done.
- Before you report, run `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` (clippy with -D warnings, fmt, tests).
- Running beside you: docket-8xg.5 (Triage on another machine's tab). Expect conflicts in Triage code; keep to your own ticket.
