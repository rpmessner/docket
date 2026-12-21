# Brief: docket-11u

## This build
- Ticket: docket-11u
- Coordinator: Herdr terminal t2j6
- Worktree: ~/dev/utils/writelock on fix/docket-11u-write-lock
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): writelock
- Base: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc
- Report: ~/dev/utils/docket/builds/docket-11u/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Fix docket-11u: a docket write killed partway (SIGKILL, a panic, a hook timeout) never leaves the repository locked for good. The write lock is released on every exit path a process can run, records its owner (pid and start time), and a later writer that finds a lock whose owner is provably dead recovers it, while a live writer's lock is never removed. The error for a held lock names the lock and its owner.


## Read first
- `AGENTS.md`; `docket show docket-11u` (read all its notes: the real cause was a window relaunch killing the window mid-write, not a long hold) in `~/dev/utils/docket`. Start at `with_write_lock` in `crates/docket-core/src/repository/write.rs`: it takes `.docket-write-lock` and `.foreman-write-lock` with `create_dir` and removes them only on a normal return.


## Tickets
docket-11u

## Skills
- `tdd`: first a test that SIGKILLs a writer holding the lock and shows the next write failing with 'File exists' on the tip; then a panicking operation; then a live holder whose lock must survive.
- `codebase-design` if the lock wants its own small module; `principles` state-machine-skeleton if the acquire/stale/recover rules grow beyond a few lines.
- `code-review`, `verify-before-claiming`.


## Decisions already made
- A guard releases the lock on normal return and on panic. SIGKILL can't run code, so a killed writer's lock is handled by owner detection on the next acquire.
- Record the owner inside the lock directory (pid and the process start time, so a reused pid isn't mistaken for the owner). Treat the lock as stale only when that exact process is gone; if ownership can't be read or checked, never break the lock: report it.
- The held-lock error names the lock path, the owner's pid and command if known, and how long it has been held, plus the safe recovery: a `docket unlock` that refuses while the owner lives is welcome if it stays small. Leave lock order and the foreman lock name alone (m5x removes it).
- Linux and macOS both run docket: use a portable way to check the owner's start time, or fall back to 'can't tell, don't break' on a platform you can't check. Say in report.md what you verified on Linux and what work_mac should check.
- The cached origin ref is current at launch; builds can't fetch. The coordinator sends 'tip moved' when it changes. Don't ask.
- No visual change. Write report.md with the RED and GREEN runs and the gate result.


## Scope and boundaries
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The integration branch is `feat/docket-dnc.37.3-split-desk` (docket.toml work_branch), never main. When told the tip moved: `git fetch origin feat/docket-dnc.37.3-split-desk && git merge FETCH_HEAD`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Final gate, after merging the integration tip, from the main checkout's root (the command reads your branch and doesn't touch the main checkout's files; gate.sh takes a machine-wide slot itself): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-11u --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. Wrap long test runs in `timeout 600`.
- Report sent as `[docket-11u report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-11u --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/writelock. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
