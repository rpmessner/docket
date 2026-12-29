# Brief: docket-bgf

## This build
- Ticket: docket-bgf
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-bgf-fake-program-race on test/docket-bgf-fake-program-race
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-bgf-fake-program-race
- Base: 94c57ebb51aa746cb58bdb7dbd2e10aa47f41209
- Report: ~/dev/utils/docket/builds/docket-bgf/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Stop the remaining test helpers that write a fake program and run it from failing with Text file busy (ETXTBSY) when tests run in parallel. Ticket: docket-bgf (`docket show docket-bgf`).


## Read first
- `docket show docket-bgf` and `docket show docket-1xt`.
- docket-1xt's fix, merged or publishing on branch `test/docket-1xt-op-fixture-race`: `crates/docket-platform/src/executable_fixture.rs`, and its report at `~/dev/utils/docket/builds/docket-1xt/report.md`. A child shell writes the file in a private directory beside its destination, then exits. Then mode 0700, and a rename into place.
- The three helpers: `crates/docket-cli/tests/jev.rs` (fake curl, op and `executable`), `crates/docket-window/src/pulls/tests.rs` (`stub`), and `crates/docket-core/src/owner_ops/tests.rs` (fake forge).


## Tickets
docket-bgf

## Skills
- `diagnosing-bugs`: loop each affected test filter under `RUST_TEST_THREADS=3` before the change, and record the failure counts. A helper that never fails in 50 rounds still gets the fix if it writes then runs; say so.
- `verify-before-claiming` before the report.


## Decisions already made
- Use docket-1xt's ordering, with the child-shell writer. Closing and renaming in the test process alone is not enough, because a parallel fork can keep the write handle.
- Reuse docket-1xt's helper only if the crate can depend on it cleanly: a dev-dependency on docket-platform test support, if one already exists. Otherwise, write a small local helper per crate. No new crate, and no production dependency.
- Tests only. No retries, sleeps or ignored tests, and no change to what the tests check.


## Scope and boundaries
In: the three named helpers, plus any other write-then-run test helper you find in docket-cli, docket-window or docket-core (list them).
Out: docket-platform (done in docket-1xt); production code.
Running siblings: docket-1xt (publishing), docket-nwi.45 and docket-nwi.46 (slot merge rounds; nwi.45 and nwi.46 also edit `crates/docket-cli/tests/slots.rs`, which you shouldn't need). Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Before and after loop counts for each affected test filter, 50 rounds under `RUST_TEST_THREADS=3`.
- Final gate, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-bgf --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`. A timeout spent entirely in the gate queue is not a failure: rerun it.
- Report with `## Review notes`. Send `[docket-bgf report] PATH` to t5cg. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-bgf --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-bgf-fake-program-race. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
