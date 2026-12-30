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

Ticket: docket-uba.12 (`docket show docket-uba.12` in `~/dev/utils/docket`), "Docket installs itself and reopens the window in a foreman run". Its body and its note are the spec: Touches, Leaves alone and How to check.

- Worktree `~/dev/utils/docket-worktrees/docket-uba.12-self-install`, branch `feat/docket-uba.12-self-install`, from origin/main b0f0f671.
- Read `docs/coordinator.md` (Install and relaunch the owner's Linux window), `scripts/install.py`, `docket ui state`, `docket install-receipt`, `declared_install` and `post_merge_commands` in `crates/docket-core/src/pull/receipt/store.rs`, and the after_merge check in `crates/docket-cli/src/connect/actions.rs`.
- How foreman runs it (foreman main ad4f2c1): after the forge confirms the approved head merged, it reads `.agents/closeout.toml` (exactly `target` and `install`) at the merge commit, fast-forwards the project's main checkout (ff-only), runs `sh -c <install>` there under a 30-minute GNU timeout that kills the process group, and sends `finish merged` with `after_merge = [<install>]` only on exit 0. Foreman stops, signals and restarts nothing itself.
- The docket project has no saved install_step, no custom steps and doesn't follow settings, so `.agents/closeout.toml` alone decides the required command.
- Before you build on it, send me the exact `install` string you propose (`[docket-uba.12 question] …`). I'll agree it with foreman's coordinator. Expected shape: run `scripts/install.py` for the checkout's HEAD, then your new docket command from the freshly installed binary, so the relaunch runs new code.
- Never touch the owner's real window or their docket data. Test against a scratch window with its own XDG dirs and a fake or recording workspace launcher. Never capture the owner's window.
- No visual change. Add no script.
- Running sibling: docket-uba.7 (board-only move, branch `feat/docket-uba.7-board-only`, touches connect tests and declares contract v5). Keep your diff narrow.

Done when: every How to check item has a test; `nice -n 19 env CARGO_BUILD_JOBS=4 cargo test -p docket-core` and the tests for the crates you changed pass; `cargo test -p docket-cli --no-default-features --test connect` passes; `cargo clippy --workspace --all-targets -- -D warnings` passes; `docs/coordinator.md`, `docs/specs/foreman.md` and the recorded conversations cover it.
