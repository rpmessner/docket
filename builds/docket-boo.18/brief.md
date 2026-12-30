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

- Ticket: docket-boo.18. Read it with `docket show docket-boo.18` in the main checkout.
- Design: the owner picked **B: inside the lane** in docket-q-33c25da1a8d4702c. Read builds/docket-boo.18/design.md in the main checkout: build that option's changes exactly as pictured, and nothing from the other option. The Copy number bubble keeps its height above the icon, lines its right edge up with the icon and is narrower (one line), so it stays inside its own lane. Words and when it appears stay the same. Do every build check in design.md's ticket-checks table: lane and split breakpoints with occupied neighbouring lanes, keyboard focus, click-to-copy and "Copied" feedback, and a card near the top of the scrolled Home area (not clipped). Add a window test that the bubble stays inside its card's lane. Name the picture changes `docket-boo.18/wide` and `docket-boo.18/narrow` as in design.md.
- Prototype for reference only: ~/dev/utils/docket-worktrees/docket-boo.18-design at f57b30b2 (branch proto/docket-boo.18-tooltip). Read it to see how the pictures were made; don't merge or cherry-pick it. Build properly from main, using the shared control kit (`kit.rs`) and the ⋯ menu that main's check requires.
- Set up the scratch fixture as separate plain commands, one per tool call (mkdir -p -m 700, cp -r, git init), with no chaining, pipes, heredocs or redirection, and write config files with your file tool. The guard refuses compound setup commands.
- Pictures: for every change in the picked option, capture before (current main) and after (your head) at the same size, theme and made-up data, in a private Sway session. Capture both sides from the same normal build profile (not a test-profile binary), against the same isolated Herdr and forge endpoint. Never capture the owner's real window or real tickets. Put the PNGs in the main checkout under builds/docket-boo.18/evidence/ with distinct names (not the design file names), and write builds/docket-boo.18/evidence/manifest.json, e.g. [{"change":"docket-boo.18/<name>","before":"x-before.png","after":"x-after.png"}], with one entry per change name in the picked option. Put other states under "extra". Put a `Captured: <full base> <full head>` line in your report, with base = `git rev-parse origin/main` after a fresh fetch.
- Worktree: ~/dev/utils/docket-worktrees/docket-boo.18-tooltip
- Branch: feat/docket-boo.18-tooltip
- Main checkout: ~/dev/utils/docket
- Coordinator: Herdr terminal t109m. Send `[docket-boo.18 report] <path>` when done.
- Before you report, run `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` (clippy with -D warnings, fmt, tests).
- Main still fails clippy on Rust 1.101 in a few known files until docket-cc1 merges; if so, show clippy gives only main's same findings, then run the later gate steps yourself and report both.
- Running beside you: docket-boo.10 (time in stage on Home cards, also touches the card's number and copy hover), docket-boo.17 (narrow Home lanes) and docket-boo.19 (Close epic confirmation), and docket-cc1 (lint fixes). Main includes #681 and #683. Keep to your ticket; merge main when I tell you it moved.

## This round

The owner approved PR #687. Then #684 (docket-boo.17, narrow Home lanes) merged into main at 67de7f10. #684 also changes `crates/docket-window/src/input_tests/home.rs`, so the approval doesn't carry over.

- Merge origin/main into your branch (no rebase) and resolve any conflict in `input_tests/home.rs`, keeping both changes.
- Retake the two picked pairs (wide, narrow) at the new main tip and your new head, same fixture and profile. Retake the extras only if Home looks different around the tooltip. Update evidence/manifest.json and give `Captured: <new main> <new head>` in report-r3.md.
- Run the Home tests, then the full workspace suite once on the final head with a private TMPDIR and an empty private XDG_DATA_HOME, so the docket-b0g slot tests don't read the live connect.lock. Report the totals. Clippy compared against main as before.
- Don't push. Report `[docket-boo.18 report] <path>`.

