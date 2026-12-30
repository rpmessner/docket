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

- Ticket: docket-boo.17. Read it with `docket show docket-boo.17` in the main checkout.
- Design: the owner picked **B: two short lanes** in docket-q-4e1a546a8f89ff80. Read builds/docket-boo.17/design.md in the main checkout: build that option's changes exactly as pictured, and nothing from the other option. Empty Building and Finishing up each become a short one-line lane (heading, zero, explanation on the same line); a lane with tickets keeps its normal layout. When Herdr is down, On deck lists approved tickets in project order with no place numbers and the note that start order waits for Herdr; when services answer it uses the normal numbered order. Wide windows stay unchanged. Do every build check in design.md's ticket-checks table: no On deck tickets with a nonempty Blocked lane, only one of Building or Finishing up empty, the full list excludes blocked and unapproved tickets, cold start, stale data, partial and offline-to-online recovery in the same window. docket-boo.16's folded warning is not on main yet: build on main as it is, and when I tell you docket-boo.16 merged, merge main, recheck its Details and Try again, and take the final pictures at that tip.
- Prototype for reference only: ~/dev/utils/docket-worktrees/docket-boo.17-design at 9edbd952 (branch proto/docket-boo.17-narrow-home). Read it to see how the pictures were made; don't merge or cherry-pick it. Build properly from main, using the shared control kit (`kit.rs`) and the ⋯ menu that main's check requires.
- Set up the scratch fixture as separate plain commands, one per tool call (mkdir -p -m 700, cp -r, git init), with no chaining, pipes, heredocs or redirection, and write config files with your file tool. The guard refuses compound setup commands.
- Pictures: for every change in the picked option, capture before (current main) and after (your head) at the same size, theme and made-up data, in a private Sway session. Capture both sides from the same normal build profile (not a test-profile binary), against the same isolated Herdr and forge endpoint. Never capture the owner's real window or real tickets. Put the PNGs in the main checkout under builds/docket-boo.17/evidence/ with distinct names (not the design file names), and write builds/docket-boo.17/evidence/manifest.json, e.g. [{"change":"docket-boo.17/<name>","before":"x-before.png","after":"x-after.png"}], with one entry per change name in the picked option. Put other states under "extra". Put a `Captured: <full base> <full head>` line in your report, with base = `git rev-parse origin/main` after a fresh fetch.
- Worktree: ~/dev/utils/docket-worktrees/docket-boo.17-narrow-home
- Branch: feat/docket-boo.17-narrow-home
- Main checkout: ~/dev/utils/docket
- Coordinator: Herdr terminal t109m. Send `[docket-boo.17 report] <path>` when done.
- Before you report, run `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` (clippy with -D warnings, fmt, tests).
- Main still fails clippy on Rust 1.101 in a few known files until docket-cc1 merges; if so, show clippy gives only main's same findings, then run the later gate steps yourself and report both.
- Running beside you: docket-boo.16 (Home's folded outage warning), docket-boo.10 (time in stage on Home cards) and docket-boo.12 (holds that wait for a machine), all in Home, and docket-cc1 (lint fixes). Main now includes #679 (Triage scope). Keep to your ticket; merge main when I tell you it moved.


## This round

#682 (docket-boo.10, time in stage on Home cards) merged into main at 404e9d7f after your pictures. It also changes `crates/docket-window/src/home/view.rs`, so the owner's approval of PR #684 does not carry over.

- Merge origin/main into your branch (no rebase) and resolve any conflicts, keeping both changes.
- Rerun Home's tests and the full gate, with Clippy compared against the new main as before.
- Retake the three picked pairs (outage, healthy, wide) at the new main tip and your new head, same fixture and profile. Retake the extras only where Home's lanes look different. Update evidence/manifest.json and give `Captured: <new main> <new head>` in report-r3.md.
- Check that a Building card with the new status line ("Building · 2 min") still fits a one-line empty Finishing up beside it in the narrow window. One extra picture is enough.
- Don't push. Report `[docket-boo.17 report] <path>`.
