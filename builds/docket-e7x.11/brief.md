# Brief: docket-e7x.11

## This build
- Ticket: docket-e7x.11
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-e7x.11-forget-machine on feat/docket-e7x.11-forget-machine
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-e7x.11-forget-machine
- Base: 817b4155200cfae0b94d04d05acab84165a58a85
- Report: ~/dev/utils/docket/builds/docket-e7x.11/report.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
Build docket-e7x.11: one command removes a machine that no longer checks in from docket's enrolled list (`checkins.json`), under the same lock and atomic write as `record_in`. Ticket: `docket show docket-e7x.11`.


## Read first
- `AGENTS.md`; `docket show docket-e7x.11`.
- `crates/docket-core/src/checkins.rs` (`record_in`, the lock, the stale limit) and `crates/docket-cli/src/checkins.rs`; how `docket updater check-ins --json` is routed in `crates/docket-cli/src/main.rs` (`updater_command`).
- The README section on revoking automatic updates.


## Tickets
docket-e7x.11

## Skills
- `tdd` at the core seam: remove a stale entry and leave others byte-identical; refuse a machine that checked in within the stale limit; unknown name fails clearly; names differing only by case are different machines; a concurrent check-in (two threads or processes) is not lost.
- `verify-before-claiming`.


## Decisions already made
- Name the command consistently with the existing `docket updater check-ins`; say in the report what you chose and why. The output tells the owner a machine still enrolled returns at its next check-in.
- No `--force` for fresh machines unless the ticket's checks need it; refuse instead.


## Scope and boundaries
In: core remove, the CLI command, tests, README lines. Out: enrollment scripts and the window.
Running siblings: docket-xg4.51 and docket-xg4.52 (window footer). Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. `git fetch` can fail from builds; use cached `origin/main`. Never touch the real `checkins.json`: tests use a scratch data dir.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Tests above pass.
- Final gate, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-e7x.11 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Small: report in the `pr` format (Summary, Evidence, Merge Danger) plus `## Review notes`. Send `[docket-e7x.11 report] PATH` to t5cg. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-e7x.11 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-e7x.11-forget-machine. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
