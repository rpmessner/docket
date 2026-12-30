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

- Ticket: docket-8xg.8. Read it with `docket show docket-8xg.8` in the main checkout.
- No design round: the owner specified this fix ("the triage view doesn't respect what project we've got selected"), and the approved Triage layout B (docket-q-db5bb66eb61e8e7a) already shows a one-project view. The ticket's Details name the cause and the limits: filter only the cards and counts by the selection (follow Home's `home_scope()`), keep every project in the data behind reasons, places and blockers, keep First's place numbers from the full list, and don't filter `triage_sources` itself, because `triage_lookup` and the ticket page's First and Pause controls use it. Cover each of the ticket's five How to check steps with a window test.
- Set up the scratch fixture as separate plain commands, one per tool call (mkdir -p -m 700, cp -r, git init), with no chaining, pipes, heredocs or redirection, and write config files with your file tool. The guard refuses compound setup commands.
- Pictures: for every change in the picked option, capture before (current main) and after (your head) at the same size, theme and made-up data, in a private Sway session. Capture both sides from the same normal build profile (not a test-profile binary), against the same isolated Herdr and forge endpoint. Never capture the owner's real window or real tickets. Put the PNGs in the main checkout under builds/docket-8xg.8/evidence/ with distinct names (not the design file names), and write builds/docket-8xg.8/evidence/manifest.json, e.g. [{"change":"docket-8xg.8/<name>","before":"x-before.png","after":"x-after.png"}], with one entry per change name in the picked option. Put other states under "extra". Put a `Captured: <full base> <full head>` line in your report, with base = `git rev-parse origin/main` after a fresh fetch.
- Worktree: ~/dev/utils/docket-worktrees/docket-8xg.8-triage-selected-project
- Branch: feat/docket-8xg.8-triage-selected-project
- Main checkout: ~/dev/utils/docket
- Coordinator: Herdr terminal t109m. Send `[docket-8xg.8 report] <path>` when done.
- Before you report, run `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` (clippy with -D warnings, fmt, tests).
- Pictures for this ticket: name the changes `docket-8xg.8/one-project` (Triage with one project selected) and `docket-8xg.8/all-projects` (All projects, unchanged order); put switching projects and a cross-project blocker under "extra".
- Running beside you: docket-boo.9 (Home replaces the Board) and docket-boo.16 (Home's outage warning), both in Home and tab code. Keep to Triage; merge main when I tell you it moved.

## This round

#679 is open but main moved under it: #680 (docket-boo.9, Home replaces the Board) merged as 5ba95034 and changed crates/docket-window/src/triage_page.rs and triage_page/view.rs, which you also change. Merge origin/main into your branch (no rebase), resolve the conflicts keeping both changes (the Board is gone on main; keep your project scoping), rerun the 14 Triage tests and the workspace tests, take both before/after pairs and the two extras again at the new origin/main tip, update the manifest, and report as report-r2.md with a fresh Captured line. Don't push. Main still fails clippy on Rust 1.101 until docket-cc1 merges; compare against main as before.
