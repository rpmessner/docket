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

- Ticket: docket-boo.11. Read it with `docket show docket-boo.11` in the main checkout.
- Design: the owner picked **B: status line with a dot** in docket-q-7455fec125a7f86c. Read builds/docket-boo.11/design.md in the main checkout: build that option's changes exactly as pictured, and nothing from the other option. A Finishing up card with a test pass running shows a small static blue dot (no action) then "Tests running · 12 min" on its status line, same size and time format as "Building · 2 min". A pass with no result after 45 minutes moves to Stuck and says "No test result after 45 min". Records without a start line still say "In review". Review with nothing recorded for 2 hours is Stuck, but not while a pass runs. Read the real build records: match the agreed `check-start` gate event (ticket Notes) to the next gate `pass`/`fail` row with the same head; a different head does not match. Use a controlled clock in tests for the 45-minute and 2-hour boundaries, and test a legacy record with no start line. Show the same state in `docket ticket-state`. Name the picture changes `docket-boo.11/wide` and `docket-boo.11/narrow` as in design.md.
- Prototype for reference only: ~/dev/utils/docket-worktrees/docket-boo.11-design at 06b4c3ab (branch proto/docket-boo.11-tests-running). Read it to see how the pictures were made; don't merge or cherry-pick it. Build properly from main, using the shared control kit (`kit.rs`) and the ⋯ menu that main's check requires.
- Set up the scratch fixture as separate plain commands, one per tool call (mkdir -p -m 700, cp -r, git init), with no chaining, pipes, heredocs or redirection, and write config files with your file tool. The guard refuses compound setup commands.
- Pictures: for every change in the picked option, capture before (current main) and after (your head) at the same size, theme and made-up data, in a private Sway session. Capture both sides from the same normal build profile (not a test-profile binary), against the same isolated Herdr and forge endpoint. Never capture the owner's real window or real tickets. Put the PNGs in the main checkout under builds/docket-boo.11/evidence/ with distinct names (not the design file names), and write builds/docket-boo.11/evidence/manifest.json, e.g. [{"change":"docket-boo.11/<name>","before":"x-before.png","after":"x-after.png"}], with one entry per change name in the picked option. Put other states under "extra". Put a `Captured: <full base> <full head>` line in your report, with base = `git rev-parse origin/main` after a fresh fetch.
- Worktree: ~/dev/utils/docket-worktrees/docket-boo.11-tests-running
- Branch: feat/docket-boo.11-tests-running
- Main checkout: ~/dev/utils/docket
- Coordinator: Herdr terminal t109m. Send `[docket-boo.11 report] <path>` when done.
- Before you report, run `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` (clippy with -D warnings, fmt, tests).
- Main still fails clippy on Rust 1.101 in a few known files until docket-cc1 merges; if so, show clippy gives only main's same findings, then run the later gate steps yourself and report both.
- Running beside you: docket-boo.17 (narrow Home lanes), docket-boo.18 (Copy number tooltip), docket-boo.19 (Close epic confirmation), docket-m5b (foreman notices) and docket-cc1 (lint fixes). Main includes #682 (time in stage on cards; your status line builds on it). Keep to your ticket; merge main when I tell you it moved.

