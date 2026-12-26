# Brief: docket-cfm

## This build
- Ticket: docket-cfm
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-cfm-load-flakes on fix/docket-cfm-load-flakes
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-cfm-load-flakes
- Base: b5ff03021482e96b665b3a695fdb2765091e33ba
- Report: ~/dev/utils/docket/builds/docket-cfm/report.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
docket-cfm: three tests stop failing under heavy machine load. Each waits on the condition it needs, not on a fixed sleep or a short lock timeout.


## Read first
- `AGENTS.md`; `docket show docket-cfm` in `~/dev/utils/docket` (names the three tests and their failure logs).
- `crates/docket-platform/src/gate_locks.rs` around line 1254, `live_orphaned_holder_is_resolved_via_proc_fd`.
- `slots::window::tests::raising_the_limit_grants_the_waiting_ticket_on_the_next_poll` (search `crates/` for it) and the slot lock timeout it hits ("another docket process held the slot lock too long"). Log: `builds/docket-ivk/gate-fail-1.log`.
- `input_tests::mermaid::the_design_pack_draws_its_state_charts_and_actor_sequence` in `crates/docket-window/src/input_tests/`. Log: `builds/docket-std/gate-fail-2.log`.


## Tickets
docket-cfm

## Skills
- `diagnosing-bugs`: reproduce each failure under load first (for example run the test in a loop while `stress --cpu 16` or a parallel cargo build runs), and record the failing rate before and after.
- Fix with a poll-with-deadline helper or a sync point (for example wait until `/proc/<pid>` shows the flock waiting, or until the grant appears). Keep each test's meaning. Don't raise global timeouts in product code to make a test pass. If a product timeout is the real bug (the slot lock), say so and ask the coordinator before changing it.
- `verify-before-claiming`.


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Test changes only, unless the diagnosis shows a product bug; then ask.
- Each fixed test passes 20 runs in a row under load.


## Scope and boundaries
- Stay in this worktree and branch; never push. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. Temp files under `/var/tmp`. Stop any load generator you start, by its PID.
- Running siblings: docket-n0r.5 (window), docket-q9m.1, docket-q9m.2, docket-vbd, docket-n0r.12.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Each test's before/after failure rate under load is in the report (20 runs after).
- Gate: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-cfm --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report: diagnosis per test, the fix, the run counts, commit SHAs, gate output. Send `[docket-cfm report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-cfm --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-cfm-load-flakes. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
