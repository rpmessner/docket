# Brief: docket-cfm

## This build
- Ticket: docket-cfm
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-cfm-load-flakes on fix/docket-cfm-load-flakes
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-cfm-load-flakes
- Base: b5ff03021482e96b665b3a695fdb2765091e33ba
- Report: ~/dev/utils/docket/builds/docket-cfm/report-r3.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
docket-cfm: three tests stop failing under heavy machine load. Each waits on the condition it needs, not on a fixed sleep or a short lock timeout.


## This round
Your report message did its job. The publish gate failed again, `builds/docket-cfm/gate-fail-4.log:1830`:

`inspect for waiter 3329413 returned Some(GateActivity { kind: BlockedOnLock, holder: GateHolder { pid: 3329410, command: "", worktree: None } }); sleep pid 3329412 comm "sleep"; holder comm Some("<gone>")`

So `inspect` reported the exited `flock` starter (pid 3329410, the pid `/proc/locks` records) as the holder, and the orphan-fd scan (`missing_holder_locks` → `find_orphan_fd_holders`) never found the live sleep that holds the fd. That's a product bug: a real gate whose lock is held by an orphan would be misreported the same way. You're cleared to fix it in `gate_locks.rs` (product code), with a unit test at the seam (`analyze` / `find_orphan_fd_holders` with a fake proc table) that reproduces this exact shape: recorded holder gone, fd held by another live process.

Find out why the scan misses it only in the publish gate. Candidates to check against the code, not guesses to apply: the scan's view of `/proc/<pid>/fd` (the sleep's fd target and how it is compared with the lock's device:inode from `/proc/locks`, including device-number formats such as `00:2c` vs major:minor), whether the scan runs at all when the recorded pid is gone but reused, and whether `procs` is read before the sleep exists. The publish gate runs `scripts/gate.sh` under `closeout.py` → `gate_slot.py` with `TMPDIR=/var/tmp` at load ~35; if you can reproduce under `gate_slot.py`, say so.

The sibling `gate.sh without flock` test has the same shape: give it the same pid-based wait and report.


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
- The new unit test fails before the fix and passes after; the integration test passes 0/20 in the gate's conditions.
- Recorded gates at the final head, the same four as round 2 (`scripts/gate.sh` first).
- Report with the root cause in one paragraph, the before/after, and `## Review notes` (Risk axis: this is gate-holder reporting). Send `[docket-cfm report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-cfm --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-cfm-load-flakes. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
