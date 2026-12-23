# Brief: docket-nwi.38

## This build
- Ticket: docket-nwi.38
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-nwi.38-gate-order on fix/docket-nwi.38-gate-order
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-nwi.38-gate-order
- Base: 29730edbf4c0191cd17c404208c147a63857b16d
- Report: ~/dev/utils/docket/builds/docket-nwi.38/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Gates waiting for a machine slot run in the order they started, so a build that has waited half an hour is not passed by one that started five minutes ago. Each waiter shows its place.


## Read first
- `AGENTS.md`; `docket show docket-nwi.38` in `~/dev/utils/docket`, including the coordinator's note from today (eight gates queued; one timed out after 3,300 s without running a check).
- `scripts/gate_slot.py` (103 lines): the slot lock files under `/tmp/docket-gate-<uid>/slot-N.lock`, the load rule that opens only slot 0 while the one-minute load is at or above the CPU count, and the polling loop. Its tests, if any (find them).
- `scripts/gate.sh` only to see how it is called; do not change it.


## Tickets
docket-nwi.38

## Skills
- `tdd`: a failing test first with three waiters started in order on one slot.
- `principles` → state-machine-skeleton if the waiter's states (queued, admitted, running, gone) need more than a loop.
- `verify-before-claiming`.


## Decisions already made
- First come, first served among waiters for the same slots. Use a mechanism that cannot leave a stale entry blocking the line: an entry whose process is gone (crashed, killed, timed out) must stop counting at once, with no clean-up step anyone has to run. Prefer something the OS releases on process exit (for example a held lock per waiter, or a queue file checked against live process ids) and say why yours cannot strand the line.
- When load lets a higher slot open, the head of the queue takes it first.
- A waiter prints its place when it starts waiting and whenever its place changes, one short line each; no spam.
- Unchanged: how many slots exist, the load rule, the command interface (`gate_slot.py -- <command>`), exit codes.
- Whether time spent queued should count against the gate's own timeout in `closeout.py gate` is the skills repo's: put a short paragraph for its coordinator in the report.


## Scope and boundaries
- `scripts/gate_slot.py` and its tests. `scripts/` is a protected path: the owner approves the pull request; list the file in the report. Do not touch `scripts/gate.sh`, lint tables, `guard/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`.
- Other gates are running on this machine right now through the current `gate_slot.py`. Run your tests against temporary lock folders only; never touch `/tmp/docket-gate-<uid>/`.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- Your base is `main` (29730edb). The machine is heavily loaded: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.
- Running siblings: docket-nwi.35 and docket-e7x.4 (also in `scripts/`, other files), docket-ys4, docket-nwi.30, docket-nwi.40, docket-nwi.42, docket-2tn, docket-xg4.35.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Tests pass for: three waiters started in order on one slot run in that order; a waiter killed while queued does not block those behind it; a waiter killed while running frees the slot; the head of the queue takes a higher slot when load opens it; places are printed.
- Final gate from the main checkout's root (a timeout spent entirely in the gate queue is not a failure: rerun): `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.38 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. If it fails only on the pull-observation lock flake (docket-p9m.19.8), rerun once.
- Report sent as `[docket-nwi.38 report] PATH`, with the protected file listed, the paragraph for the skills coordinator, and a `## Review notes` section.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.38 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-nwi.38-gate-order. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
