# Brief: docket-nwi.58

## This build
- Ticket: docket-nwi.58
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-nwi.58-test-threads on fix/docket-nwi.58-test-threads
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-nwi.58-test-threads
- Base: f0b9d14a47ba9e59f39e7d67f58d98aa525ff9bc
- Report: ~/dev/utils/docket/builds/docket-nwi.58/report.md
- Test-session model: google-ai-ultra/gemini-4-neon

## Goal
Fix docket-nwi.58: the docket-window test program piles up thousands of runnable threads and about 5 GB of memory, which stalls the desktop even under `nice -n 19` and `RUST_TEST_THREADS=3`. Ticket: `docket show docket-nwi.58`.


## Read first
- `AGENTS.md`; `docket show docket-nwi.58`.
- `scripts/gate.sh` (how the window tests run), the docket-window test harness (`crates/docket-window/src/input_tests*`, test helpers that build windows, runtimes, thread pools, timers or file watchers), and any per-test executor or GPU/text setup.


## Tickets
docket-nwi.58

## Skills
- `diagnosing-bugs` first: run the docket-window test binary alone and sample its thread count (`/proc/<pid>/status` Threads) and RSS each second; then narrow to the tests or helpers that start the threads (bisect by test filter). Put the samples in the report.
- Fix the cause (for example a pool, runtime or watcher created per test and never joined, or a global left alive), then repeat the same sampling over a full run.
- `verify-before-claiming`.


## Decisions already made
- Every test still runs and checks what it checked. Skipping or ignoring tests is not a fix; lowering parallelism alone is not a fix unless the cause is shown to be expected per-test cost.


## Scope and boundaries
In: the docket-window test harness and helpers, `scripts/gate.sh` only if it is the cause. Out: product code unless a product type leaks threads (say so plainly if it does).
Running siblings: docket-nwi.57 (slot history reads), docket-c9s.7 and docket-xg4.49 (window builds, publishing soon), docket-c9s.6 (publishing). Keep edits narrow and say which shared test files you touched.
The machine is the one stalling: run sampling with `nice -n 19` and stop a run as soon as threads pass about 500. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. `git fetch` can fail from builds; use cached `origin/main`.


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- Before and after samples (peak threads, peak RSS, run time) for a full docket-window test run, with a small, steady thread count after.
- All tests pass.
- Final gate, run once from the main checkout's root: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.58 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report in the `pr` format with `## Review notes`. Send `[docket-nwi.58 report] PATH` to t5cg. Don't push.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-nwi.58 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-nwi.58-test-threads. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
