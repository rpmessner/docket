# Brief: docket-cfm

## This build
- Ticket: docket-cfm
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-cfm-load-flakes on fix/docket-cfm-load-flakes
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-cfm-load-flakes
- Base: b5ff03021482e96b665b3a695fdb2765091e33ba
- Report: ~/dev/utils/docket/builds/docket-cfm/report-r2.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
docket-cfm: three tests stop failing under heavy machine load. Each waits on the condition it needs, not on a fixed sleep or a short lock timeout.


## This round
The publish gate (full `scripts/gate.sh`, run by `closeout.py publish` with `TMPDIR=/var/tmp`, load ~35) failed on the fixed test anyway: `builds/docket-cfm/gate-fail-3.log` line 1827, `gate_locks.rs:1310: assertion failed: wait.holder.command.contains("sleep 30")`. So for 20 s `inspect` never reported the sleep as the holder, while your local loops passed 0/100. That's the fourth publish this test has failed.

1. **Make the failure explain itself.** When the poll ends without the sleep as holder, the assertion message must print what `inspect` returned for the waiter (kind, holder pid, command, comm, worktree) and the sleep's real pid.
2. **Assert identity, not text.** Get the orphan's pid (for example `sh -c 'sleep 30 & echo $!'` with stdout piped) and poll for `holder.pid == that pid`; keep the command check only as a secondary message. Kill that pid in cleanup whether or not `inspect` found it.
3. **Reproduce in the gate's conditions before claiming it fixed:** `TMPDIR=/var/tmp`, the full workspace test run in parallel (not the test alone), under load. If it still fails, the printed holder says why: report it (a real `inspect` bug, such as PID reuse or the wrong lock holder, is product work: describe it and ask me before changing product code).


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
- The test passes 0/N failures in the gate's conditions, with N and the load stated.
- The same gates as before, recorded at the final head: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-cfm --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh' --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 cargo test -p docket-platform --lib gate_locks' --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 cargo test -p docket-cli --bin docket slots::window' --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 cargo test -p docket-window --lib mermaid'`.
- Report as before, plus what the printed holder showed if the old form failed for you. Send `[docket-cfm report] PATH`.
- Your branch now has a merge of main and the publish commit (`8de17261`, `be88fbf6`); keep them.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-cfm --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-cfm-load-flakes. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
