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

- Ticket: docket-boo.16. Read it with `docket show docket-boo.16` in the main checkout.
- Design: the owner picked **A: inline disclosure** in docket-q-f40406977fcd25df. Read builds/docket-boo.16/design.md in the main checkout: build that option's changes exactly as pictured, and nothing from the other option. Keep every notice's words, per-project reasons and each Try again. Do every build check in design.md's ticket-checks table: keyboard (Tab, Enter, Space, visible focus), a bounded list for many projects, long reasons that wrap without hiding Try again, one service recovering while the other stays down, and a retry that fails. Include a fixture with no Finishing up cards so the rows check can't pass just because the first lane has a card. For the outage speed check, rerun docket-boo.9's paired benchmark (builds/docket-boo.9/report.md, round 2, outage case) with Board release 0ddc08a4 against your Home build, and report control and first populated frame, cold and warm; if Home still shows no rows on warm switches, stop and tell me with the numbers.
- Prototype for reference only: ~/dev/utils/docket-worktrees/docket-boo.16-design at 443a74b3 (branch proto/docket-boo.16-outage-notices). Read it to see how the pictures were made; don't merge or cherry-pick it. Build properly from main, using the shared control kit (`kit.rs`) and the ⋯ menu that main's check requires.
- Set up the scratch fixture as separate plain commands, one per tool call (mkdir -p -m 700, cp -r, git init), with no chaining, pipes, heredocs or redirection, and write config files with your file tool. The guard refuses compound setup commands.
- Pictures: for every change in the picked option, capture before (current main) and after (your head) at the same size, theme and made-up data, in a private Sway session. Capture both sides from the same normal build profile (not a test-profile binary), against the same isolated Herdr and forge endpoint. Never capture the owner's real window or real tickets. Put the PNGs in the main checkout under builds/docket-boo.16/evidence/ with distinct names (not the design file names), and write builds/docket-boo.16/evidence/manifest.json, e.g. [{"change":"docket-boo.16/<name>","before":"x-before.png","after":"x-after.png"}], with one entry per change name in the picked option. Put other states under "extra". Put a `Captured: <full base> <full head>` line in your report, with base = `git rev-parse origin/main` after a fresh fetch.
- Worktree: ~/dev/utils/docket-worktrees/docket-boo.16-outage-notices
- Branch: feat/docket-boo.16-outage-notices
- Main checkout: ~/dev/utils/docket
- Coordinator: Herdr terminal t109m. Send `[docket-boo.16 report] <path>` when done.
- Before you report, run `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` (clippy with -D warnings, fmt, tests).
- Running beside you: docket-boo.9 (Home replaces the Board), not yet merged, which removes the Board and changes how Home first draws (shared window snapshot). Expect conflicts in Home's code. Build and test on today's main now; when I tell you docket-boo.9 merged, merge main, rerun the speed check, and take the final pictures at that tip.

