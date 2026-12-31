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

**Ticket:** docket-uba.7, "The board is the only flow: move every project over and delete the old one" (feature, priority 0, ahead of everything). Read it with `docket show docket-uba.7` from the main checkout `~/dev/utils/docket`, and read instruction 571858350d33 on docket-uba (`docket show docket-uba`). That instruction replaces the owner-run switch from docket-uba.5.
**Branch / worktree:** `feat/docket-uba.7-board-only` at `~/dev/utils/docket-worktrees/docket-uba.7-board-only`, from main 73bc4818.
**Report:** `~/dev/utils/docket/builds/docket-uba.7/report.md`.

**The owner's words:** "SWITCHED OFF? WTF would it even have an option to be switched on or off w/ other code running at hte same time? in what world is that a sane result?" The board is simply what docket is. No setting, command or per-project switch brings the old flow back.

**What to build, in this order.** You may land 1–2 as a first PR and 3 right behind it, both in this ticket, if that is faster. Tell me when 1–2 is ready.
1. **Automatic move.** Loading a project without saved columns converts it, using the existing preview mapping from docket-uba.5 (`column_preview`, `repository/columns/cutover.rs`). This covers every registered project and All projects, with no owner command.
   - Uncertain cards go to Backlog, without a card to the owner. List them in the report.
   - docket-nwi.70 and docket-nwi.71 go to Backlog (docket-q-893b2315d003d192).
   - **Nothing may start by itself after the move.** Parked, paused, held and unscheduled work, form-engine's included, sits in Backlog. Only work that was really running or in review keeps its place.
   - Running builds, open questions, steps, exact-commit merge approvals, slot limits and closed history stay as they are.
   - The move must be safe to run twice and must leave a ticket file diff a person can read and restore from git.
2. **Window.** Home is the board, in every project and in All projects. Triage and the Backlog page are gone. At the owner's narrow window (972×595) the board's columns are visible.
3. **Delete the old flow:**
   - `docket column switch`, the cutover gate, `DOCKET_SAVED_BOARD`, `saved_columns_view()` and every branch for a project that hasn't switched;
   - the old Home lanes and the Triage and Backlog pages;
   - the old Go, pause, hold, First and project-parking controls and commands;
   - `pickup.rs` and `ticket_state.rs`, as `docs/specs/flow.md` says.

   Keep whatever the board, slots, questions, steps and merge approvals still use. If removing something would break one of them, stop and tell me.
4. **Contract and docs.** Declare the consumer-contract change in the README's consumer contract. Update `docs/coordinator.md` and the README. In the report, list every old command that skills, dotfiles, foreman or form-engine coordinators must stop using, with its replacement. I'll send them that list. Don't edit those repos.

**Pictures (Specified look):** "let's merge the 'triage' and 'home' pages into one kanban board taht behaves like one and everything else flows downstream from that". Capture main 73bc4818 and your head from the same normal build, same made-up data, at 972×595 and 1642×685:
- Home in one project;
- Home in All projects;
- the former Triage tab position.

Name them `before-<size>-<view>.png` and `after-<size>-<view>.png` in `builds/docket-uba.7/evidence/`. Never capture the owner's real window or real data. Use a scratch `XDG_DATA_HOME` and scratch project copies.

**Install safety.** Don't install, and don't touch `~/.local/share/docket` or any real project's ticket files. Prove the move on copies of every registered project's tickets folder: read the list from the real config, then copy each project into `/var/tmp`. Report per project how many tickets went to each column, and confirm nothing is startable that wasn't before.

**Running siblings:** none. Main is clean, and the full gate passes since #706.

**Done when:**
- a test fails first and then passes for each of:
  - the automatic move (including that held, paused and unscheduled work lands in Backlog);
  - running twice;
  - All projects;
- the window tests for the board Home pass at both sizes;
- `rg` finds no old-flow page, switch, setting or env var;
- `timeout 900 bash .agents/skills/verify-slots/verify-slots.sh` and `timeout 900 bash .agents/skills/verify-collisions/verify-collisions.sh` pass;
- the full `scripts/gate.sh` passes with an empty private `XDG_DATA_HOME`.

List every command and its result in the report.


## This round (fresh agent, handover from t10j7)

You're taking over docket-uba.7 from an agent whose context filled up. The worktree is clean at `4927d592`. Read `builds/docket-uba.7/report.md` first, especially **Resume here**: it says exactly what's done, what's left and which shared pieces to keep. Then finish everything left in one turn. Don't stop between items, and don't send progress messages unless you're blocked.

1. Port `instruction::release_resumed` off the old hold mutation, keeping foreman runs occupied until Finish.
2. Switch Graph's fallback reads to saved cards without restyling anything. Remove the retired Triage reader and the core ticket-state projection together.
3. Move the shared window pieces that are still used (`go::slots`, `go::receipts::row`, `go::pictures::Target`, `go::approval_error`, `go::wording`) beside their active owners. Then delete the internal Triage, Backlog, Go, First and pause handlers and core `pickup.rs` / `ticket_state.rs`. Keep the core Hold codec only for the one-time migration.
4. Get the old-flow rg clean, apart from Graph's `saved_columns_view` (docket-uba.9 owns that) and the migration codec.
5. Fix the red core (7 targets) and CLI (24 targets) suites by porting fixtures to board moves and the slot protocol. Keep approval, Stop, migration, slot and lifecycle coverage, and remove assertions for deleted controls. Never make Go live again or lower the lint floor.
6. Then merge `origin/main` (now includes #715, docket-uba.12: missing-command refusal lines, empty after_merge refused, `docket ui relaunch`, `.agents/closeout.toml`). Keep both sides, and rerun `--test connect` on its own.
7. Run workspace Clippy with `-D warnings` and the core, CLI, window and connect suites, sequentially under `nice -n 19` with 4 jobs. Update report.md, commit, and send `[docket-uba.7 report] <path>`.

Don't push or install, and don't touch the owner's window or data. The Board's look is approved as in the evidence pictures, so don't change it. If an item can't be finished without changing what the owner sees or what capacity grants, stop on that item only, tell me with a recommendation, and carry on with the rest.

## Round 3 (fresh agent, handover from t10kb at 7e968a13)

Read `builds/docket-uba.7/report.md` → **This round** and **Still open** first. The worktree is clean at `7e968a13`, with main through #716 already merged. Decisions on the two open points:

- **Stale grant regression** (`rescheduling_does_not_restore_the_grant_taken_back_by_putting_aside`): do what the report recommends. Pin the board scheduling revision to each unused start grant, and revalidate it under the machine lock before reuse or redemption, so Ready → Backlog → Ready with no poll in between can't redeem the old grant. The test's original expectation stands. Extend verify-slots or verify-collisions to cover a saved Ready → Backlog → Ready move between polls.
- **`map_work_is_never_ranked_or_counted`**: under the board, a card the owner has moved to Ready is ordinary scheduled work, so a Ready `wayfinder:task` gets a grant. The `wayfinder:map` grouping card is still never on the board and never ranked. Update that test to say exactly this, and keep the map-card exclusion asserted.

Then finish everything in **Still open** in one turn. Don't stop between items, and don't send progress messages unless you're blocked:
1. Delete the remaining old flow: `board_active()` branches, legacy reads and hold handling in `docket-core/src/pickup.rs` (keep only the old hold decoder the one-time migration needs), and the Work approvals handlers in `crates/docket-window/src/go.rs` and `backlog.rs`. Leave only Graph's `saved_columns_view` display branches for docket-uba.9.
2. Make the core, CLI and window suites green by porting fixtures to board moves and the slot protocol. Delete tests only for controls that no longer exist, and keep approval, Stop, migration, slot and lifecycle coverage. Never make Go live again, waive failures or lower the lint floor.
3. Get the old-flow rg clean apart from those named exceptions.
4. Run workspace Clippy with `-D warnings`, verify-slots, verify-collisions and the full core, CLI and window suites plus connect, sequentially under `nice -n 19` with 4 jobs.

Commit after each item. If your context passes about 80%, commit, update **Resume here** in report.md and send `[docket-uba.7 handover] <path>`. When everything is green, update report.md and send `[docket-uba.7 report] <path>`. Don't push or install, and don't touch the owner's window or data.

## Round 4 (fresh agent, handover from t10ks at 476a2588)

Read `builds/docket-uba.7/report.md` → **Resume here — continuation at 476a2588** first. Everything you need is there: what's done, the three open items in order, and the runner (PID 686774) checking the committed head. Wait for that runner's exit files before starting any heavy build. Don't edit source while it compiles if you want its results as a baseline.

Finish the three open items in one turn, without stopping between items or sending progress messages unless you're blocked. Keep every constraint in the earlier rounds: the migration codec and synthetic step import stay, historical records stay untouched, Graph's `saved_columns_view` is the one named exception, and nothing about Graph's look changes. Port active paths (topbar and rail names, Research results and so on) instead of deleting their tests. Delete tests only for retired controls. Never make Go live again, waive failures or lower the lint floor.

Check your context with `hc read "$HC_TERMINAL_ID" --lines 3` (the footer percentage) after each item. At about 80%, commit, update **Resume here** and send `[docket-uba.7 handover] <path>`. When the full core, CLI and window suites, standalone connect, both proof scripts and workspace Clippy are green at a clean head, and the old-flow rg is clean apart from the named exceptions, update report.md and send `[docket-uba.7 report] <path>`. Don't push or install.

## Round 5 (fresh agent, production only, from 1cbb51fc)

Read `builds/docket-uba.7/report.md` → **Resume here** first. docket-uba.7 is now split by file:
- **You (docket-uba.7):** production code in every crate, plus the core test suite (`crates/docket-core/tests/` and core unit tests). Delete the retired Go/Triage write chains and the remaining `board_active()` guards (`repository.rs` `ready_go`, `repository/columns.rs`, `repository/store.rs`, `repository/write/triage.rs`, `columns/cutover.rs`). Keep the read-only Hold migration codec and the synthetic step import, and leave historical records untouched. Get the old-flow rg clean apart from Graph's `saved_columns_view` and the migration codec. Get the core suite green.
- **docket-uba.13** (t10kv): `crates/docket-window/src/input_tests/wake.rs` and `wake/`.
- **docket-uba.14** (t10kw): `crates/docket-window/src/input_tests.rs` and every other window test file.
- **docket-uba.15** (t10kx): every file under `crates/docket-cli/tests/`.

Don't edit any of their files. If a production change breaks one of their tests, tell me the test and what changed, and I'll pass it on. They merge their branches into this one through me, so commit often and keep the head clean so they can merge it.

You may run the full core suite, and Clippy on production targets, sequentially under `nice -n 19` with 4 jobs. Ask me before running any other full suite. Check your context after each item with `hc read "$HC_TERMINAL_ID" --lines 3`. At about 80%, commit, update **Resume here** and send `[docket-uba.7 handover] <path>`. When production cleanup, the rg and the core suite are done, send `[docket-uba.7 report] <path>`. Don't push or install.

## Never run branch docket on real data (added after the 15:24 incident)

A board-branch docket binary run from a linked worktree resolves the REAL main checkout and migrates it on load. That broke the owner's window on 2026-12-30. Never put a branch binary on PATH. Never run it with its working directory in any real repo or any worktree of one, not even with private XDG homes. Use it only inside a scratch copy made with `cp -r` into `/var/tmp`, with its own `git init`. Commit hooks and `docket check` in your worktree use only the installed binary: run git with `PATH="$HOME/.cargo/bin:$PATH"`. If the installed binary refuses something, tell the coordinator.

## Round 6 (fresh agent, picture review, from c70936fe)

Read `builds/docket-uba.7/report.md` → **Resume here — PR picture review** first. The worktree is clean at `c70936fe`, and all test branches are merged. Finish these in one turn:

1. **Graph grouping badge leak.** `map.rs` passes `repo.get(p.id()).map(Ticket::column)` to `graph_tile`. A grouping epic has no card, so both the Finished Ramp renewal tile and the Idle Ferry service tile show a default "Backlog" badge. Show no stage badge on a grouping tile. Keep the saved-board summary and count wording, and the board/fallback distinction the report describes. Fix both map call sites. Write a focused test that fails before and passes after. No other restyling.
2. **"Needs you ?" on Graph.** Find out why the chip shows `?` in the after picture. The report names `local_decision_count` and `decision_tally`. If the fictional data simply has no forge remote, so the pull count is genuinely unknown, prove it: the same chip with valid pull evidence shows a number on Graph. Then say so in the report. If the count never resolves on Graph when it should, fix it. Never hide a real unknown count.
3. Run the focused Graph and picker tests, production window clippy and the commit hook. Don't run full suites: I run the full check after you.
4. Retake every Graph picture (focus and map, 972x595 and 1642x685) at your new head, against the same `3f7a93e0` before images. Use the same binaries recipe, a private headless compositor and the pristine fictional fixture, overwriting in `evidence/`. Look at each picture yourself for anything off before reporting.
5. Update the top of the report with the new head and results, then send me the report path.

Check your context with `hc read "$HC_TERMINAL_ID" --lines 3`, and hand over at about 80%.
