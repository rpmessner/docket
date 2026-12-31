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

Ticket: docket-uba.16 (`docket show docket-uba.16` in `~/dev/utils/docket`), "Port the Graph and layout window tests to the board". Worktree `~/dev/utils/docket-worktrees/docket-uba.16-graph-layout-tests`, branch `test/docket-uba.16-graph-layout-tests`, based on docket-uba.14 at `4ee3630f`, which includes the board branch through `cd9d235c` and the ported shared helpers.

Your files, under `crates/docket-window/src/input_tests/`: `graph_backlog.rs`, `graph_fit.rs`, `graph_stages.rs`, `graph_unblocks.rs`, `graph_factory.rs`, `reveal_bounds.rs`, `scroll_cue.rs`, `scroll_padding.rs`, `stalled_asks.rs`, plus any subfolders of those names. Nothing else. `input_tests.rs` and all other window test files belong to docket-uba.14, so if you need a helper changed, ask me. Original failures: `/var/tmp/docket-uba.7.w0Ft8P/r4-window.log`. Some are already fixed, so reproduce each one in a focused run first. docket-uba.14's report (`builds/docket-uba.14/report.md`) shows how the shared fixtures now set up saved board state.

- Base: `feat/docket-uba.7-board-only` at `cd9d235c`. Read `~/dev/utils/docket/builds/docket-uba.7/report.md` → **Resume here** for what the board build changed: Work approvals, Backlog and Triage pages are gone, Graph batch Approve and Close epic are gone, old sessions reopen on Questions or Board, and the Board project picker has a semantic test target. The full brief's rules are in `~/dev/utils/docket/builds/docket-uba.7/brief.md`.
- Running siblings, all merging into the same branch: docket-uba.7 itself (t10kt: production code, core and CLI suites; it won't edit window test files) and docket-uba.14 (other window tests, t-new) and docket-uba.15 (CLI tests). Stay strictly inside the files your ticket lists. If a test needs a production change, don't make it: send `[<ticket> question]` to me with the test and the change, and I'll pass it to docket-uba.7.
- Run only focused tests (`cargo test -p docket-window --lib <module>`), under `nice -n 19` with `CARGO_BUILD_JOBS=4`, using a private `CARGO_TARGET_DIR` in `/var/tmp` for your worktree. Never run the full window suite: only one full suite runs on the machine at a time, and the combined branch gets it at the end.
- Use private XDG homes. Never touch the owner's window or data.
- Commit as you go on your branch. When your files pass, rebase or merge the latest `feat/docket-uba.7-board-only` into your branch, rerun your focused tests, and report the head. I merge it into the board branch. Don't push.
- Check your context with `hc read "$HC_TERMINAL_ID" --lines 3`. At about 80%, commit and send `[<ticket> handover] <report path>` with what's left.

Done when every test in your files passes or is deleted because it only covers a retired control, and the report names each such control. Nothing is waived.

## Never run branch docket on real data

Never put a branch binary on PATH, and never run it in a real repo or any worktree of one. Only inside a `cp -r` scratch copy in `/var/tmp` with its own `git init`. Commit with `PATH="$HOME/.cargo/bin:$PATH" git commit` in your normal environment, without private XDG variables.
