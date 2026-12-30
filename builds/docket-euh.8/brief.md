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

- Ticket: docket-euh.8. Read it with `docket show docket-euh.8` in the main checkout.
- Design: the owner picked **A: Review desk layout** in docket-q-e3c9db80032edb77. Read builds/docket-euh.8/design.md in the main checkout: build that option's changes exactly as pictured, and nothing from the other option. Match the Review desk question card from #668 exactly; keep the open menu inside the card and window.
- Prototype for reference only: ~/dev/utils/docket-worktrees/docket-euh.8-design at 6aae8e69 (branch proto/docket-euh.8-design). Read it to see how the pictures were made; don't merge or cherry-pick it. Build properly from main, using the shared control kit (`kit.rs`) and the ⋯ menu that main's check requires.
- Set up the scratch fixture as separate plain commands, one per tool call (mkdir -p -m 700, cp -r, git init), with no chaining, pipes, heredocs or redirection, and write config files with your file tool. The guard refuses compound setup commands.
- Pictures: for every change in the picked option, capture before (current main) and after (your head) at the same size, theme and made-up data, in a private Sway session. Capture both sides from the same normal build profile (not a test-profile binary), against the same isolated Herdr and forge endpoint. Never capture the owner's real window or real tickets. Put the PNGs in the main checkout under builds/docket-euh.8/evidence/ with distinct names (not the design file names), and write builds/docket-euh.8/evidence/manifest.json, e.g. [{"change":"docket-euh.8/<name>","before":"x-before.png","after":"x-after.png"}], with one entry per change name in the picked option. Put other states under "extra". Put a `Captured: <full base> <full head>` line in your report, with base = `git rev-parse origin/main` after a fresh fetch.
- Worktree: ~/dev/utils/docket-worktrees/docket-euh.8-questions-one-button
- Branch: feat/docket-euh.8-questions-one-button
- Main checkout: ~/dev/utils/docket
- Coordinator: Herdr terminal t109m. Send `[docket-euh.8 report] <path>` when done.
- Before you report, run `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` (clippy with -D warnings, fmt, tests).
- Running beside you, all window changes: docket-euh.6 (another machine's tab), docket-8xg.3 (Triage page), docket-boo.6 (Home work table). Expect conflicts in shared window code; keep to your own ticket.

## This round

- #670 (another machine's tab) merged into main and changed two files this branch also changes: crates/docket-window/src/menu/row.rs and crates/docket-window/src/questions/cards.rs. That voids the Approve, so: merge origin/main into your branch (git fetch, then git merge --no-edit origin/main), resolve any conflict keeping both changes, run the focused tests, then recapture all three manifest pairs and the two extras from the same fresh fixture copies at the new head, with before = the new origin/main.
- Rerun the gate, write report-r3.md (or the next free report path) with the new Captured line, and send the report.
