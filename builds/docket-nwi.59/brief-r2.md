# Brief: docket-nwi.59

## This build
- Ticket: docket-nwi.59
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-nwi.59-capacity-projects on fix/docket-nwi.59-capacity-projects
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-nwi.59-capacity-projects
- Base: 89368c7765a66ed634f312904e5f16877807cf04
- Report: ~/dev/utils/docket/builds/docket-nwi.59/report-r2.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
Fix docket-nwi.59: `docket capacity --json` takes about 3.4 s wall and 4.2 s CPU even with a tiny slot history; 2.6 s of that is `Machine::projects(..)` in `crates/docket-cli/src/slots.rs`. Ticket: `docket show docket-nwi.59`.


## This round
Good diagnosis and identical output. One change before publishing:

The owner's desktop has been freezing under process storms (docket-nwi.58, docket-nwi.57). Up to 16 Git processes per project, on top of one thread per project, can put well over 100 Git processes up at once on a `capacity` run, and the window and coordinators run it often. Bound it per run, not per project: one shared limit across all projects of `min(8, available_parallelism / 2)` concurrent Git checkout reads (at least 1). Keep the order-preserving fold.

- Test: the shared limit is respected across projects (for example, a counter of live workers never exceeds the limit with several projects).
- Re-measure `capacity --json` wall/CPU on main + change, and on nwi.57 + change if you can, as before; diff the JSON again.
- Rerun verify-slots and the final gate once, then send `[docket-nwi.59 report] PATH`.

## Read first
- `AGENTS.md`; `docket show docket-nwi.59`; `builds/docket-nwi.57/report.md` (how it was measured).
- `crates/docket-cli/src/slots.rs` (`Machine::read`, `Machine::projects`) and what it reads per project: tickets, Git, forge, Herdr, collision footprints.


## Tickets
docket-nwi.59

## Skills
- `diagnosing-bugs` first: time each part of `projects(..)` per project on this machine (read-only; set `XDG_DATA_HOME` to a scratch copy if you need the history) and name what dominates. Put the numbers in the report.
- Then fix the dominant cost (for example repeated Git or forge calls, a full ticket parse where a summary would do, or work `ready --go` already avoids), with a test that the result is unchanged.
- `verify-slots` (capacity feeds grants) and `verify-before-claiming`.


## Decisions already made
- Slot decisions and their order don't change: diff `capacity --json` before and after on the same state.
- Keep scratch copies small and delete them before you report; never leave GBs on `/tmp` (it is in memory).


## Scope and boundaries
In: the project read behind `capacity` and its tests. Out: the history read (docket-nwi.57, publishing) and the collision writer (docket-nwi.60, building now in `crates/docket-core/src/slots/`).
Running siblings: docket-nwi.60, docket-1ph.17 (window), docket-c9s.7 (window, waiting). Keep edits small and say which shared files you touched.
Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. `git fetch` can fail from builds; use cached `origin/main`.


## Browser checks
None.


## Design
None: nothing a user sees changes.

## Done when
- `docket capacity --json` on this machine under 1 second, same output as before (show the diff).
- verify-slots passes.
- Final gate, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.59 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report in the `pr` format with before and after numbers and `## Review notes`. Send `[docket-nwi.59 report] PATH` to t5cg. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.59 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-nwi.59-capacity-projects. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
