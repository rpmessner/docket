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

- Ticket: docket-boo.10. Read it with `docket show docket-boo.10` in the main checkout.
- Design: the owner picked **A: on the status line** in docket-q-5fd6ac5447c7ae53. Read builds/docket-boo.10/design.md in the main checkout: build that option's changes exactly as pictured, and nothing from the other option. Both facts come from build records; a record without them shows nothing; a new stage or round restarts the time (including a round counter that changes without a fresh stage timestamp, which the design round did not establish). On a narrow card the ticket number gives way first. Show the same facts in the read-only command's output. Verify live refresh and the ticket number's hover and copy behavior still work.
- Prototype for reference only: ~/dev/utils/docket-worktrees/docket-boo.10-design at 6d11c1f2 (branch proto/docket-boo.10-stage-time). Read it to see how the pictures were made; don't merge or cherry-pick it. Build properly from main, using the shared control kit (`kit.rs`) and the ⋯ menu that main's check requires.
- Set up the scratch fixture as separate plain commands, one per tool call (mkdir -p -m 700, cp -r, git init), with no chaining, pipes, heredocs or redirection, and write config files with your file tool. The guard refuses compound setup commands.
- Pictures: for every change in the picked option, capture before (current main) and after (your head) at the same size, theme and made-up data, in a private Sway session. Capture both sides from the same normal build profile (not a test-profile binary), against the same isolated Herdr and forge endpoint. Never capture the owner's real window or real tickets. Put the PNGs in the main checkout under builds/docket-boo.10/evidence/ with distinct names (not the design file names), and write builds/docket-boo.10/evidence/manifest.json, e.g. [{"change":"docket-boo.10/<name>","before":"x-before.png","after":"x-after.png"}], with one entry per change name in the picked option. Put other states under "extra". Put a `Captured: <full base> <full head>` line in your report, with base = `git rev-parse origin/main` after a fresh fetch.
- Worktree: ~/dev/utils/docket-worktrees/docket-boo.10-stage-time
- Branch: feat/docket-boo.10-stage-time
- Main checkout: ~/dev/utils/docket
- Coordinator: Herdr terminal t109m. Send `[docket-boo.10 report] <path>` when done.
- Before you report, run `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` (clippy with -D warnings, fmt, tests).
- Main still fails clippy on Rust 1.101 in a few known files until docket-cc1 merges; if so, show clippy gives only main's same findings, then run the later gate steps yourself and report both.
- Running beside you: docket-boo.16 (Home's outage warning) and docket-boo.12 (holds that wait for a machine), both in Home, and docket-cc1 (lint fixes). Keep to your ticket; merge main when I tell you it moved.


## This round

#681 (docket-boo.12, machine holds) merged into main at 151a8520 after your pictures. It changes five files your branch also changes: `docket-cli/src/ticket_state.rs`, `docket-cli/tests/ticket_state.rs`, `docket-core/src/ticket_state.rs`, `docket-window/src/display_state.rs` and `docket-window/src/home/view.rs`. Your PR #682 is open. Its owner approval does not carry over a merge that touches those files.

- Merge origin/main into your branch (no rebase) and resolve any conflicts, keeping both changes.
- Rerun the focused ticket_state and Home tests and the full gate, with Clippy compared against the new main as before.
- Retake both picked pairs (wide, narrow) and the extras at the new main tip and your new head, same fixture and profile. Update evidence/manifest.json and give `Captured: <new main> <new head>` in report-r3.md.
- Check that a machine hold from #681 still shows correctly on Home next to your status lines. One extra picture is enough.
- Don't push. Report `[docket-boo.10 report] <path>`.
