# docket-nwi.51: Publish gate fix

`scripts/test_gate_slot.py:142–146` now requires exactly two lines after the last queue-position update: one slot-wait line, then one total-time line. The strict anchors reject duplicates, reversed lines, and extra output. No other assertion matches all of stderr. This round changed no production code, FIFO behavior, or gate steps.

## Evidence

Before the edit, `nice -n 19 python3 -m unittest discover -s scripts -p test_gate_slot.py -k test_killed_waiters_stop_counting_toward_place` reproduced the publish failure in 6.08s. The test expected only the slot line, but received both `gate: slot 1 of 1 after 6s wait` and `gate: total 6s (including slot wait)`. After the edit, `nice -n 19 python3 -m unittest discover -s scripts -p test_gate_slot.py` passed all 12 tests in 20.54s, including FIFO admission and killed-waiter cleanup.

The performance runs are from [round 1](report.md). This round did not change performance code. Each median uses two successful desktop runs per variant under ordinary concurrent load, with three build jobs and three test threads. The paired warm runs better isolate test execution. Values are in seconds.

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
| Total including queue | 897.8 | 565.5 | 1045 | 512 |
| Test compile/link | 50.1 | 46.2 | 1.28 | 0.32 |
| Window test binary | 355.0 | 253.6 | 358.10 | 257.28 |
| Linked merge test binary | 116.1 | 109.0 | 124.95 | 105.80 |
| Records merge test binary | 53.9 | 55.2 | 60.17 | 56.81 |

The initial target was a 30% reduction. The warm admitted gate saved 141s, or 22%. Workspace tests saved 134s, or 21%. Neither met the target, and neither speedup counts the shorter queue wait. The four runs executed the same 2,087 Rust tests across 85 suites, with none ignored. The round-1 report has the pre-edit median and maximum for the historical sample and the raw log paths.

The round-1 planted Rust failure still documents the gate's failure path: a wrong assertion in `crates/docket-cli/tests/discovery.rs` returned 101, logged `test 2s` and a 78s total including a 74s slot wait, then stopped before `deny`. The assertion was restored and the targeted check passed in 2.47s. Evidence is in `.pi/nwi51/{planted-gate,planted-targeted,green-targeted}.log` in the build worktree. This round's pre-fix publish log also shows the Python failure stopped the gate after `script-tests` and printed the total.

## Proposed fix-round targeted check

In the dispatch fix-round brief, before `closeout.py gate`, run the known failing test by its exact name. This Rust command went red and green in round 1:

```sh
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 INSTA_UPDATE=no /usr/sbin/mise exec -- cargo test --locked -p docket-cli --test discovery tests::skill_workflow_in_a_fresh_checkout -- --exact
```

For this Python failure, the equivalent was `nice -n 19 python3 -m unittest discover -s scripts -p test_gate_slot.py -k test_killed_waiters_stop_counting_toward_place`. Run the preflight in the build worktree and fix failures there before taking a gate slot. A preflight pass does not replace the full recorded gate. The earlier review routed this change and retention of successful gate timing output to the skills coordinator. This round did not edit skills files. Dispatch still captures successful gate output without retaining the timing lines in its receipt.

## Review notes

- **Standards: Ready.** Reviewed against brief base `9da5efc5811d919e5dd25fa582dfe23b8ec46847` and isolated this ticket's changes against merge parent `679b574191c8939b34a607dca786712578865c73`. `git diff --check` is clean against the merge parent. The older base comparison includes pre-existing trailing whitespace at `builds/docket-p9m.19.15/report.md:29`, inherited from main and left alone. `docket check` returned valid with zero errors and tracker warnings for other tickets. No unrelated main changes were re-reviewed.
- **Spec: Ready for the fix round.** The anchored pattern keeps nwi.38's first-and-once slot assertion and requires nwi.51's total. All eight gate steps remain in order. The prior review accepted the measured target miss. The original timing hunk is still isolated in `scripts/gate_slot.py:134,139–140`. No admission-fd change from nwi.50 is part of this build.
- **Risk: Ready.** Real subprocess tests prove FIFO admission and killed-waiter cleanup still pass with the timing line. The test-only fix cannot change production output or lock handling. The cheapest pre-merge check is the targeted Python command above. Native macOS Rust execution and a controlled cold-cache run remain unverified, as in round 1.

## Final gate

Fix commit and passing HEAD: `5b3af4af37b36358468140e3a5f642986f6340b7`. The worktree is clean. No push. Gate terminal `t79y` exited normally; no test-agent terminals were started.

Exact command run once after committing, from the main checkout:

```sh
cd ~/dev/utils/docket
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.51 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Exit 0. Terminal output:

```text
check_gate docket-nwi.51: ok
gates perf/docket-nwi.51-gate-time: ok
```

`builds/docket-nwi.51/gates.json` records one command, `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`, with exit 0 at the passing HEAD. The receipt uses local tracking base `679b574191c8939b34a607dca786712578865c73`.
