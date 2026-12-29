# Brief: docket-nwi.60

## This build
- Ticket: docket-nwi.60
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-nwi.60-collision-writes on fix/docket-nwi.60-collision-writes
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-nwi.60-collision-writes
- Base: 89368c7765a66ed634f312904e5f16877807cf04
- Report: ~/dev/utils/docket/builds/docket-nwi.60/report.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
Fix docket-nwi.60: the slot history grows 60-70k `collision` lines a day at about 2.9 KB each, because every sibling head move writes a full verdict (about 35 blockers plus footprint paths). Write far less without changing what a replay sees. Ticket: `docket show docket-nwi.60`.


## Read first
- `AGENTS.md`; `docket show docket-nwi.60`; `builds/docket-nwi.57/report.md` and `crates/docket-core/src/slots/history/summary.rs` once docket-nwi.57 merges (it is publishing; until then read it on branch `fix/docket-nwi.57-history-read`): it lists exactly which fields of which observations a replay reads.
- The collision event writer in `crates/docket-core/src/slots/` and the replay readers (`previous`, `collision_waits`, `rosters`, `collision_past`, `replay_attempts`, `replayed_grant_id`, `previous_attempt`, `last_start_index`, `pin_retirements`).


## Tickets
docket-nwi.60

## Skills
- `diagnosing-bugs` first: on a small copy of the live history, count how many collision lines repeat the previous verdict for the same ticket, and how big each part of a line is.
- Then `tdd`: a test that replaying a history written by the new writer gives the same grants, waits and order as the old writer for the same events, and that a line whose verdict didn't change is either not written or written small.
- `verify-slots` (required) and `verify-before-claiming`.


## Decisions already made
- Never delete or rewrite existing lines. Replay identifies grants by line number, so a change in how many lines are written must not shift what replay sees: prove it in the test.
- If the safe fix needs a format change older readers can't parse, stop and tell me before doing it.
- Keep scratch copies small and delete them before you report; `/tmp` is in memory.


## Scope and boundaries
In: the collision writer, its tests, and the read side only if needed. Out: `capacity`'s project read (docket-nwi.59, building now in `crates/docket-cli/src/slots.rs`).
Running siblings: docket-nwi.59, docket-1ph.17 (window), docket-c9s.7 (window, waiting). docket-nwi.57 touches `slots/history*` and `slots/reading*` and is publishing: base your work on it if it has merged by the time you need it, and say which shared files you touched.
Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. `git fetch` can fail from builds; use cached `origin/main`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Measured: lines and bytes written for the same event sequence before and after.
- Replay equivalence test and verify-slots pass.
- Final gate, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.60 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report in the `pr` format with `## Review notes`. Send `[docket-nwi.60 report] PATH` to t5cg. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.60 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-nwi.60-collision-writes. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
