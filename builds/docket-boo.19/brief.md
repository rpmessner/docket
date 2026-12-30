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

- Ticket: docket-boo.19. Read it with `docket show docket-boo.19` in the main checkout.
- No design round: the owner specified this fix ("the action button moves w/ the confirm, it should be in the same space"). Confirm takes Close epic's place on the right, Cancel sits to its left, and the question replaces "Finished · N closed" on the left; words and the confirmation step stay the same. The ticket's Details name the function (`finished_controls` in backlog.rs) and the other caller (`epic_confirmation`, also used from a menu and in the compact map tile): check both still fit. Add the window test the ticket asks for, and do every How to check step, including a narrow window and the keyboard. The Specified line for your PR is `Design: Specified: the owner described the look`.
- Set up the scratch fixture as separate plain commands, one per tool call (mkdir -p -m 700, cp -r, git init), with no chaining, pipes, heredocs or redirection, and write config files with your file tool. The guard refuses compound setup commands.
- Pictures: for every change in the picked option, capture before (current main) and after (your head) at the same size, theme and made-up data, in a private Sway session. Capture both sides from the same normal build profile (not a test-profile binary), against the same isolated Herdr and forge endpoint. Never capture the owner's real window or real tickets. Put the PNGs in the main checkout under builds/docket-boo.19/evidence/ with distinct names (not the design file names), and write builds/docket-boo.19/evidence/manifest.json, e.g. [{"change":"docket-boo.19/<name>","before":"x-before.png","after":"x-after.png"}], with one entry per change name in the picked option. Put other states under "extra". Put a `Captured: <full base> <full head>` line in your report, with base = `git rev-parse origin/main` after a fresh fetch.
- Worktree: ~/dev/utils/docket-worktrees/docket-boo.19-confirm-in-place
- Branch: feat/docket-boo.19-confirm-in-place
- Main checkout: ~/dev/utils/docket
- Coordinator: Herdr terminal t109m. Send `[docket-boo.19 report] <path>` when done.
- Before you report, run `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` (clippy with -D warnings, fmt, tests).
- Pictures for this ticket: name the changes `docket-boo.19/confirming` (Home's Finished row after clicking Close epic, wide window) and `docket-boo.19/narrow` (the same in a narrow window). Before is main in the same state. Put the resting row, the row after Cancel, and the menu and map-tile confirmations under "extra".
- Main still fails clippy on Rust 1.101 in a few known files until docket-cc1 merges; if so, show clippy gives only main's same findings, then run the later gate steps yourself and report both.
- Running beside you: docket-boo.16 (Home's outage warning), docket-boo.10 (time in stage on Home cards) and docket-boo.17 (narrow Home lanes), all in Home, and docket-cc1 (lint fixes). Keep to the Finished row and its confirmation; merge main when I tell you it moved.

## This round

Docket sent PR #685 back: its `Captured:` base (a363939e) is no longer main. #682 merged into main at 404e9d7f. That merge shares no files with your branch, but the PR's pictures must be taken at the current main.

- Merge origin/main into your branch (no rebase).
- Rebuild both sides and retake the two picked pairs (confirming, narrow) and the extras at the new main tip and your new head, same fixture and profile. Update evidence/manifest.json and give `Captured: <new main> <new head>` in report-r2.md.
- Rerun the finished-row window test and the full gate (Clippy compared against the new main).
- Don't push. Report `[docket-boo.19 report] <path>`.

