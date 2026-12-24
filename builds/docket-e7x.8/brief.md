# Brief: docket-e7x.8

## This build
- Ticket: docket-e7x.8
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-e7x.8-install-lock on fix/docket-e7x.8-install-lock
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-e7x.8-install-lock
- Base: 7db0b7b17d5e899adfb210d94a813d7c285d6ae9
- Report: ~/dev/utils/docket/builds/docket-e7x.8/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
When a hand install holds the install lock while the Mac updater wakes, the updater records a retryable "waiting for the install lock" state and tries again later, instead of crashing with a traceback.


## Read first
- `AGENTS.md`; `docket show docket-e7x.8` in `~/dev/utils/docket`.
- `scripts/updater.py`: `Updater.run` holds `with locked_install():` outside its `try`, so the `BlockingIOError` escapes. Compare how a failed receipt read becomes a retryable state.
- docket-e7x.4's branch `origin/fix/docket-e7x.4-updater-build` (head 8b093680, accepted, waiting for its Mac check). It reworked `scripts/updater.py`, `scripts/updater_schedule.py` and `scripts/managed.py`. Its report is `builds/docket-e7x.4/report.md`.


## Tickets
docket-e7x.8

## Skills
- `tdd` in the updater's existing tests (`scripts/updater_checks.py` or `scripts/test_*.py`):
  - With the install lock held by another process, `Updater.run` returns a retryable state and no traceback.
  - The next run after the lock is released proceeds.
  - The scheduled path records the state without a failed check-in.
- `verify-before-claiming`.


## Decisions already made
- First merge `origin/fix/docket-e7x.4-updater-build` into your branch, and build on top of it. This pull request publishes after e7x.4 merges; until then its diff includes e7x.4.
- A busy lock is retryable, like a failed receipt read. What the lock protects and the install script do not change.
- `scripts/` is protected: the owner approves this change on the pull request. Touch only what the fix needs.


## Scope and boundaries
- `scripts/updater.py`, `scripts/enrollment.py` (only if needed), `scripts/updater_schedule.py` (only if the scheduled path needs it), and their tests. No other protected files: lint tables, `guard/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Do not touch any Mac. The Mac checks session confirms afterwards.
- The machine is loaded and the owner is using it: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.
- Sibling: docket-e7x.6 also edits `scripts/mac/check.sh` (not this ticket's file).


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- The new tests pass and failed before the change.
- `DOCKET_TEST_CLI=<compiled CLI> python3 -B scripts/updater_checks.py` and `python3 -B -m unittest discover -s scripts -p 'test_*.py'` pass.
- Final gate from the main checkout's root: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-e7x.8 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report sent as `[docket-e7x.8 report] PATH`, with a `## Review notes` section and the step the Mac checks session should run.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-e7x.8 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-e7x.8-install-lock. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
