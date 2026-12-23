# Brief: docket-1xt

## This build
- Ticket: docket-1xt
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-1xt-op-fixture-race on test/docket-1xt-op-fixture-race
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-1xt-op-fixture-race
- Base: 09095a451a59766db9c4a1eefb14241181330e9e
- Report: ~/dev/utils/docket/builds/docket-1xt/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Stop the docket-platform `op` tests failing with Text file busy (ETXTBSY): the fake `op` script a test writes must never be run while it is still open for writing. Ticket: docket-1xt (`docket show docket-1xt`).


## Read first
- `docket show docket-1xt`.
- `docket show docket-hkf`: the same race was fixed for the coordinator tests in pull request 279. Find that fix with `git log --grep docket-hkf` and reuse its approach.
- The `op` module tests in `crates/docket-platform` (search for `reads_the_secret_from_stdout_with_no_newline_flag` and `a_slow_op_times_out_at_the_deadline`).


## Tickets
docket-1xt

## Skills
- `diagnosing-bugs`: reproduce first. Loop the `op::tests` filter under `RUST_TEST_THREADS=3` until it fails (the nwi.51 builder saw it in round 2 of 5), and record the failure count over a fixed number of runs.
- `verify-before-claiming` before the report.


## Decisions already made
- Tests only: the op code itself and what each test checks stay the same.
- Write the fake script to a temporary name, close it, then rename it into place (or write it once as a shared fixture, as docket-hkf did). No retry loops, sleeps or ignored tests.
- If other docket-platform test helpers write and run scripts the same way, fix them in the same patch and list them in the report.


## Scope and boundaries
In: the docket-platform test helpers that write and then run fake programs.
Out: production code; other crates' helpers (name any you notice in the report instead).
Running siblings: docket-nwi.51 (gate timing; it found this race and also runs full gates). Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Before and after loop counts: the `op::tests` filter run 50 times under `RUST_TEST_THREADS=3`, with the failures before the fix and 0 after.
- Final gate, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-1xt --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. A timeout spent entirely in the gate queue is not a failure: rerun it.
- Report with `## Review notes`. Send `[docket-1xt report] PATH` to t5cg. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-1xt --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-1xt-op-fixture-race. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
