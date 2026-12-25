# Brief: docket-s24.2

## This build
- Ticket: docket-s24.2
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-s24.2-idle-reads on feat/docket-s24.2-idle-reads
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-s24.2-idle-reads
- Base: a0fdd6b78106f539a00a046c524a0118d2c5c1b9
- Report: ~/dev/utils/docket/builds/docket-s24.2/report.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
The window stops listing pull requests every minute for repos nobody is looking at: parked repos, and repos whose pull requests are not on screen. Opening the Pull requests screen reads at once. Everything that needs pull request facts (Go pickup, wake checks, Approve, merge checks) still gets them.


## Read first
- `AGENTS.md`; `docket show docket-s24.2` and `docket show docket-s24` in `~/dev/utils/docket`.
- The audit: `git show origin/docs/docket-zoc-github-audit:notes/2026-12-25-research-github-usage.md` (PR #603).
- `crates/docket-window/src/pulls.rs` (`fetch_pulls`, the 1 s tick, the parked check for manual refresh) and `pulls/refresh.rs` (`PERIOD`).
- Every reader of the cached listing: `go/pickup.rs` (pickup and `read_failed`, from docket-nwi.62), `wake.rs`, the stalled list, the Approve button, slot/collision rosters. Map them before cutting.


## Tickets
docket-s24.2

## Skills
- First list each listing reader and what it needs: fresh, or recent enough. Put that list in the report.
- `tdd` at the refresh schedule: a parked repo is never ticked; a repo off screen is ticked at a slower period (or only when a reader asks), chosen so the readers above stay correct; opening the screen triggers an immediate read. Use the window's simulated-input tests.
- A regression test that Go pickup still reads `in_review` for a ticket with an open pull request in a repo whose screen is closed.
- `verify-before-claiming` before the report: with one window and the screen closed, count `gh pr list` calls over a few minutes with a stub `gh`.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Correct pickups and wake checks beat savings: if a reader needs a fresh listing, keep it fresh for that repo, and say so in the report.
- Parked repos: no background reads at all.
- No change to the fields read (docket-s24.3) or refusal logging (docket-s24.1).


## Scope and boundaries
In: `crates/docket-window/src/pulls.rs`, `pulls/refresh.rs`, the readers only where they ask for a read, tests.
Out: the screen's look, the fields read, the CLI, skills scripts. If a change would show on screen (for example a staler time on the Pull requests screen), stop and ask the coordinator.
Running sibling: docket-s24.1 (log why GitHub refused a read) in `pulls/throttle.rs`, `pulls/forge.rs` and the CLI. Keep clear of those files; publish merges the base. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- The tests above pass, with the readers list and the call counts before and after in the report.
- Final gates, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-s24.2 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report with the new schedule, the readers list, call counts, test names and `## Review notes`. Send `[docket-s24.2 report] PATH` to the coordinator. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-s24.2 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-s24.2-idle-reads. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
