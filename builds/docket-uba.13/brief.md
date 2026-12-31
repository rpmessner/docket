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

Ticket: docket-uba.13 (`docket show docket-uba.13` in `~/dev/utils/docket`), "Port the window wake tests to the board". Worktree `~/dev/utils/docket-worktrees/docket-uba.13-wake-tests`, branch `test/docket-uba.13-wake-tests`.

Your files: `crates/docket-window/src/input_tests/wake.rs` and `crates/docket-window/src/input_tests/wake/`. nothing else. The shared helpers in `input_tests.rs` belong to docket-uba.14 (the other window test agent); put any new helper you need inside the wake files. docket-uba.7 recently touched `wake.rs` and `wake/{scoped,send_back,steps}.rs`. Your module had 128 failures in the last full run.

- Base: `feat/docket-uba.7-board-only` at `a112a075`. Read `~/dev/utils/docket/builds/docket-uba.7/report.md` → **Resume here** for what the board build changed: Work approvals, Backlog and Triage pages are gone, Graph batch Approve and Close epic are gone, old sessions reopen on Questions or Board, and the Board project picker has a semantic test target. The full brief's rules are in `~/dev/utils/docket/builds/docket-uba.7/brief.md`.
- Running siblings, all merging into the same branch: docket-uba.7 itself (t10kt: production code, core and CLI suites; it won't edit window test files) and the other window test agent (named below). Stay strictly inside the files your ticket lists. If a test needs a production change, don't make it: send `[<ticket> question]` to me with the test and the change, and I'll pass it to docket-uba.7.
- Run only focused tests (`cargo test -p docket-window --lib <module>`), under `nice -n 19` with `CARGO_BUILD_JOBS=4`, using a private `CARGO_TARGET_DIR` in `/var/tmp` for your worktree. Never run the full window suite: only one full suite runs on the machine at a time, and the combined branch gets it at the end.
- Use private XDG homes. Never touch the owner's window or data.
- Commit as you go on your branch. When your files pass, rebase or merge the latest `feat/docket-uba.7-board-only` into your branch, rerun your focused tests, and report the head. I merge it into the board branch. Don't push.
- Check your context with `hc read "$HC_TERMINAL_ID" --lines 3`. At about 80%, commit and send `[<ticket> handover] <report path>` with what's left.

Done when every test in your files passes or is deleted because it only covers a retired control, and the report names each such control. Nothing is waived.

## Never run branch docket on real data (added after the 15:24 incident)

A board-branch docket binary run from a linked worktree resolves the REAL main checkout and migrates it on load. That broke the owner's window on 2026-12-30. Never put a branch binary on PATH. Never run it with its working directory in any real repo or any worktree of one, not even with private XDG homes. Use it only inside a scratch copy made with `cp -r` into `/var/tmp`, with its own `git init`. Commit hooks and `docket check` in your worktree use only the installed binary: run git with `PATH="$HOME/.cargo/bin:$PATH"`. If the installed binary refuses something, tell the coordinator.
