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

- Ticket: docket-boo.9. Read it with `docket show docket-boo.9` in the main checkout.
- Design: the owner picked **B: filter menu** in docket-q-0b82a24250ac7460. Read builds/docket-boo.9/design.md in the main checkout: build that option's changes exactly as pictured, and nothing from the other option. Delete the Board, its epic map, filters, lanes and state everywhere (this window and another machine's tab); keep List, Backlog, Timeline and Graph. The agents' `board` command and a saved Board tab open Home. Do every build check in design.md's ticket-checks table, including check 1 (all views agree on every open ticket) and check 9 (Home for all projects no slower than the saved Board time in builds/docket-boo.1/report.md; time the first populated frame too, so a loading skeleton can't pass). If check 9 fails, stop and tell me with the numbers. Update the README and the Board parts of the main docket spec. In B's menu, keep the checkmark and test opening, dismissal and focus return.
- Prototype for reference only: ~/dev/utils/docket-worktrees/docket-boo.9-design at 9bab436e (branch proto/docket-boo.9-home-replaces-board). Read it to see how the pictures were made; don't merge or cherry-pick it. Build properly from main, using the shared control kit (`kit.rs`) and the ⋯ menu that main's check requires.
- Set up the scratch fixture as separate plain commands, one per tool call (mkdir -p -m 700, cp -r, git init), with no chaining, pipes, heredocs or redirection, and write config files with your file tool. The guard refuses compound setup commands.
- Pictures: for every change in the picked option, capture before (current main) and after (your head) at the same size, theme and made-up data, in a private Sway session. Capture both sides from the same normal build profile (not a test-profile binary), against the same isolated Herdr and forge endpoint. Never capture the owner's real window or real tickets. Put the PNGs in the main checkout under builds/docket-boo.9/evidence/ with distinct names (not the design file names), and write builds/docket-boo.9/evidence/manifest.json, e.g. [{"change":"docket-boo.9/<name>","before":"x-before.png","after":"x-after.png"}], with one entry per change name in the picked option. Put other states under "extra". Put a `Captured: <full base> <full head>` line in your report, with base = `git rev-parse origin/main` after a fresh fetch.
- Worktree: ~/dev/utils/docket-worktrees/docket-boo.9-home-replaces-board
- Branch: feat/docket-boo.9-home-replaces-board
- Main checkout: ~/dev/utils/docket
- Coordinator: Herdr terminal t109m. Send `[docket-boo.9 report] <path>` when done.
- Before you report, run `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` (clippy with -D warnings, fmt, tests).
- Running beside you: docket-8xg.6 (Triage replaces Timeline), which removes Timeline from the same tab rows and is nearly done. Expect conflicts in the tab lists; keep Timeline as main has it, and merge main when I tell you it moved.

## This round

Your check 9 report is read. Make the first two fixes from your report, inside this ticket:

1. Home draws from the window's latest complete snapshot in both scopes, with lanes and footer from that snapshot and one clock. Refresh in the background; show the loading state only when there is no snapshot for the selected project(s). The late supplemental page merges in and never replaces rows that are already drawn.
2. Home stops reading the evidence twice. Share the window's observations; read only Home's extra Landed and closure data off the UI thread, cache it by project, and merge it in. The CLI stays a passive one-shot reader.

Do not change how the notices look in this round: grouping them behind a disclosure is a visual change the owner has not picked. Instead measure two cases with fresh, alternating Board and Home release runs on the same private copy: (a) Herdr and forge available, the normal case, and (b) the outage case you ran. Report control and first populated frame, cold and warm, for both builds in both cases.

- If Home is no slower than the current Board in case (a), and in case (b) the only gap is notices filling the viewport, continue: commit, run the full gate, run the full ticket-state parity check (check 1), take the final pictures and report. Put the case (b) numbers and a picture of the warm outage frame in the report as a known gap, and suggest the notice grouping as a follow-up design.
- If Home is still slower in case (a), stop and report the numbers before committing.

## This round (r3)

Report-r2 is read. Nothing here needs the owner; keep going to a finished build:

1. Fix the seven regressions that pass on main with Rust 1.101.0: the three Pull-card keyboard focus tests, the three narrow remote revision tests and `kit::rail_close`.
2. Finish moving the surviving-view tests off Board setup. Delete only tests that assert Board itself.
3. Check 1, rendered: for every open ticket in the frozen eight-project copy, compare the state and reason each surviving view shows (Home, List, Graph, Triage, Backlog and the ticket reader) against the CLI rows at one timestamp. Do it from the views' own row models in a test, not screenshots. Report the count and any differences.
4. Finish the native local saved-Board and footer keyboard cases.
5. Commit, run the full gate on Rust 1.101.0, take the final before/after pictures at a fresh `origin/main` with the manifest (one entry per picked change; the warm outage frame as an extra), and report as report-r3.md with the check 9 table.

If one of these turns out to be a bug on main rather than in your change, tell me and leave it.
