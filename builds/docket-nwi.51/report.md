# docket-nwi.51 — Gate timing and window test speed

The warm gate saved **2m21s after admission** (653s → 512s, 22%). The workspace test step saved **2m14s** (636s → 502s, 21%). Both fell short of the 30% target set after the initial measurement. The gate still runs all eight checks. It now reports elapsed time for failed steps and total time including the slot wait.

## Measurement

Before editing, historical `builds/*/gate*.log` files showed these median / max times in seconds: slot wait **76 / 2911** (168 admissions); fmt **2 / 5** (167); clippy **19 / 117** (95); workspace tests **733 / 938** (15); deny **1 / 1**; lint floor **0 / 1**; guard text **1 / 1**; script tests **5 / 6**. None of those logs contained all eight step timings. Among the 15 completed Rust test steps, compile/link was **56 / 109**, the window test binary **385 / 500**, linked merge **105 / 210**, and records merge **52 / 145**. Window execution, not compile/link, was the largest measured cost.

Same-base desktop runs below used `nice -n 19`, three build jobs and three test threads, with other work running. Medians use two successful runs per variant; the first runs had different cache states. The warm pair isolates the test execution change better. All values are seconds. A zero step time is below the script's one-second resolution.

| Measurement | Before median | After median | Warm before | Warm after |
|---|---:|---:|---:|---:|
| Slot wait | 196 | 0 | 392 | 0 |
| fmt | 1.5 | 2.5 | 2 | 3 |
| clippy | 31.5 | 4 | 9 | 0 |
| test | 662 | 552 | 636 | 502 |
| deny | 0.5 | 0.5 | 0 | 1 |
| lint-floor | 0 | 0 | 0 | 0 |
| guard-text | 1 | 1 | 1 | 1 |
| script-tests | 4.5 | 5 | 4 | 5 |
| mac-tests | 0.5 | 0 | 1 | 0 |
| Admitted gate | 701.8 | 565.5 | 653 | 512 |
| Total, including queue | 897.8 | 565.5 | 1045 | 512 |
| Test compile/link | 50.1 | 46.2 | 1.28 | 0.32 |
| Window test binary | 355.0 | 253.6 | 358.10 | 257.28 |
| Linked merge test binary | 116.1 | 109.0 | 124.95 | 105.80 |
| Records merge test binary | 53.9 | 55.2 | 60.17 | 56.81 |

The queue varied between runs. None of the speedup claims count the shorter wait. The four successful runs contain the same multiset of 2,087 Rust test names across 85 suites, with no ignored Rust tests. Raw logs: `/tmp/docket-nwi.51-before.log` and `.pi/nwi51/{before-warm,after-first,after-warm-repeat}.log` in the build worktree.

## Changes and checks

- `Cargo.toml:17–26` optimizes seven test-profile dependencies used in real GPUI layout, font shaping, rasterization and PNG encoding. Sampling the baseline window binary found work in those paths and in Git subprocesses. Three paired runs of the nine `input_tests::kit::rail_` tests dropped from a 5.92s median to 3.30s. Optimizing `docket-window` itself added a 50s rebuild with no improvement in a second paired sample (3.64s vs 3.65s), so it stayed unoptimized. No shared target dir, feature changes or test filters in the gate.
- `scripts/gate.sh:10–16` prints the failing step's timing and propagates its original status. The **only** changes to `scripts/gate_slot.py` are at lines 95 and 100–101 in `main`: start a monotonic timer before `acquire`, print total after the child returns. Preserve those lines when integrating nwi.38's FIFO code; `acquire`, slot count, load threshold and signals were not changed. nwi.50's admission fd was not implemented here.
- `.pi/nwi51/test_timing.py` failed first because the total line was missing, then passed, including a subprocess held behind a real lock. The existing eight gate slot tests passed. The timing probe is scratch evidence, not a change to the protected test file.
- A deliberately wrong stderr assertion in `crates/docket-cli/tests/discovery.rs` failed the targeted check and the full gate with exit **101**. The gate logged `slot 2 of 3 after 74s wait`, `test 2s`, `total 78s (including slot wait)` and did not go on to `deny`. The assertion was restored; the targeted check passed in 2.47s wall. Logs: `.pi/nwi51/{planted-targeted,planted-gate,green-targeted}.log`.
- One warm measurement failed on a separate fake-`op` fixture race, `ExecutableFileBusy` (Linux ETXTBSY). The unoptimized baseline binary reproduced that errno in `a_slow_op_times_out_at_the_deadline` (round 2/5 with three test threads). The coordinator filed **docket-1xt**. No test was modified or skipped for it. The warm repeat and final gate both passed.

## Proposed fix-round targeted check

In the dispatch fix-round brief, put a preflight directly before the required `closeout.py gate` command. For a known failing Rust integration test, use the package, test binary and exact name from the failure log. This example was verified red and green in this build:

```sh
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 INSTA_UPDATE=no /usr/sbin/mise exec -- cargo test --locked -p docket-cli --test discovery tests::skill_workflow_in_a_fresh_checkout -- --exact
```

Use `--lib` in place of `--test <binary>` for unit tests. Run in the build worktree. If it fails, fix locally and rerun the preflight before asking for a machine gate slot. Do not issue a gate receipt for the preflight. A pass still requires the original full recorded gate. Route this through the skills repo's dispatch fix-round instructions (`closeout.md`, “checks failed”); no skills files changed. `closeout.py` currently keeps failure logs but discards successful gate stdout/stderr. Keeping timing lines from successful closeouts for the window is a separate skills change; the gate itself emits those lines on stderr.

## Review notes

- **Standards — Ready.** Reviewed `9da5efc5811d919e5dd25fa582dfe23b8ec46847...HEAD`. No lint settings, suppressions, dependencies or test sources changed. Protected script commit accepted after owner approval `docket-q-0ae3acf691421847`. `git diff --check` passed. Main-checkout `docket check`: valid, zero errors, 27 existing tracker warnings.
- **Spec — Ready, with measured target miss.** All eight checks remain in order, and an actual failing Rust assertion stops the gate. The warm admitted gate is 22% faster, not 30%. Slot wait is measured but not optimized. FIFO, admission fd, CI and skills edits are out of scope.
- **Risk — Ready.** The failure probe proves the timing wrapper preserves the check's status with a real queue wait. The Cargo test unit graphs for Linux and aarch64 macOS show `debug_assertions=true` and `overflow_checks=true` for every compiled optimized unit. Native macOS Rust execution and a controlled cold-cache after-run were not measured. FIFO and fd integration were not tested on this pinned build branch.

## Final gate and commits

Passing HEAD: `394651c73048284a9721ca2a7157dd610f519795`. Worktree clean. Commits: `3773d40825db2b312dad7bea8403067fd27fa111` (timing) and `394651c73048284a9721ca2a7157dd610f519795` (test profile). No push.

Exact command run in Herdr `t72h`, after both commits, exit 0:

```sh
cd ~/dev/utils/docket
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.51 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Output: `check_gate docket-nwi.51: ok`; `gates perf/docket-nwi.51-gate-time: ok`. `builds/docket-nwi.51/gates.json` records that single gate command with exit 0 at the passing HEAD. The receipt observed local tracking base `b07ab20c4ff6bb4f993c153b19775d9c6e2798b8`; this build was not merged or rebased.
