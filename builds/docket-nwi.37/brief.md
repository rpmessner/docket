# Brief: docket-nwi.37

## This build
- Ticket: docket-nwi.37
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-nwi.37-stopped-rejoin on fix/docket-nwi.37-stopped-rejoin
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-nwi.37-stopped-rejoin
- Base: 29730edbf4c0191cd17c404208c147a63857b16d
- Report: ~/dev/utils/docket/builds/docket-nwi.37/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
A ticket whose build was started and then went away gets back into the slot line by itself, so it can be granted again without anyone knowing a special command; and `docket capacity --json` stops counting tickets that are not in the line under `excluded.waiting_for_slot`.


## Read first
- `AGENTS.md`; `docket show docket-nwi.37` in `~/dev/utils/docket`: its Details give the observed wait history and the code path (`crates/docket-core/src/slots/reading.rs`, `slots/lifecycle.rs`, `capacity.rs`; the line numbers are from an older revision, find them again on `main`).
- The repo skill `verify-slots` (`.agents/skills/verify-slots/`): the slot model check to run with the changed lifecycle. The capacity model the skill checks is on the branch `wip/docket-nwi.15-slot-model` (unreviewed, not on main); read it there if useful, do not merge it. `main` now also has `crates/docket-core/src/slots/reading/collision_model.rs` and the `verify-collisions` skill (pull request 505): run verify-collisions as well, since you change the slot lifecycle.
- docket-xg4.44 (merged as pull request 502) defined Stalled for the window: a claimed ticket with no build that is out of the slot line with no live grant is Stalled ("No build running"). Your change makes such a ticket rejoin the line when it is startable, which is consistent; check its tests still pass.


## Tickets
docket-nwi.37

## Skills
- `tdd` from wait-history fixtures, one failing test first per line under Done when.
- `principles` → state-machine-skeleton: the lifecycle is a declared table in `slots/lifecycle.rs`; change the table, not a side branch.
- `diagnosing-bugs`: reproduce the observed history (startable, waiting, granted, started, freed, then nothing) before fixing.
- `verify-slots`; `verify-before-claiming`.


## Decisions already made
- Preferred fix: a Stopped job whose ticket is startable again (open, approved, unheld, no open ask) and has no live build and no current report rejoins the line by itself, as its original kind. Take the other route (keep the explicit ask, name the state in `ready --go`, launcher asks) only if the model shows the first can over-admit; then stop and tell me before building it, because the launcher lives in the skills repo.
- A job stopped because its build reported (in review, publish pending, design pick pending) stays out, as today.
- `excluded.waiting_for_slot` counts only tickets that are in the line; approved unclaimed tickets not in it get their own named count. The name and meaning of the new count go in the report: consumers read this JSON (see docket-nwi.35).
- No window change.


## Scope and boundaries
- `crates/docket-core/src/slots/`, `capacity.rs`, the CLI output that reports them, and their tests.
- No protected files: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Your base is `main` (29730edb). The machine is heavily loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`, wrap long test runs in `timeout 600`.
- Running siblings in the same files: docket-nwi.30 (pull request 488: an idle window reuses unchanged slot ranks; touches `crates/docket-core/src/slots/reading.rs` and `crates/docket-cli/src/slots.rs`; it is in its final gate and will likely merge first, so keep your change small and expect to merge it). Others: docket-nwi.35 (consumer contract), docket-ys4 (park record).


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Tests pass for: the observed history (startable, waiting, granted, started, freed; ticket open, approved, unheld, no terminal, no report) puts the ticket back in `docket capacity` waiting on the next read, grants it when a slot is free, and shows it as waiting for a slot in `docket ready --go`; the same for kinds new and design_round; a job stopped because its build reported stays out; `excluded.waiting_for_slot` counts only tickets in the line.
- `verify-slots` passes with the changed lifecycle; say what it explored.
- Final gate from the main checkout's root (a timeout spent entirely in the gate queue is not a failure: rerun): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.37 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. If it fails only on the pull-observation lock flake (docket-p9m.19.8), rerun once.
- Report sent as `[docket-nwi.37 report] PATH`, with the changed JSON and a `## Review notes` section.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.37 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-nwi.37-stopped-rejoin. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
