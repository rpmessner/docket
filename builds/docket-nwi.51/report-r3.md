# docket-nwi.51: Tip merge resolution

The conflict is resolved at `3902396ab7797e08e51906643265944128daf657`, with parents `22416fe04601230bf6c5ffefd58dd84ee6ccde1c` and `7a422b75ccd0770afece2a6110f3cbfde73ea1b8`. The worktree is clean. Nothing was pushed.

`scripts/gate_slot.py` keeps main's FIFO queue and admission protocol. The timer starts before `waiting`, and the total prints to stderr after the check exits. With a working admission pipe, the slot-wait line remains `progress` on that pipe, before `acquired`. Without a working pipe, the prose slot-wait line goes to stderr. `scripts/test_gate_slot.py` checks both timing lines without weakening the admission sequence, stderr fallback, and exit status assertions. This round did not change `Cargo.toml` or `scripts/gate.sh`.

## Evidence

The focused admission-pipe test first failed against main's wrapper because stderr lacked the total. After restoring the timer, `nice -n 19 python3 -m unittest discover -s scripts -p test_gate_slot.py -v` passed all 15 tests in 27.187s. The tests cover FIFO, dead waiters, both output channels, a closed admission reader, an exit status of 3, and the check not inheriting the admission fd.

[Round 1](report.md) measured these desktop runs under ordinary concurrent load. Medians use two runs per variant. The warm pair better isolates test execution. All times are seconds. This round did not rerun the benchmark.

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

The warm admitted gate was 22% faster, short of the 30% target the coordinator accepted in [review](review.md). This excludes queue savings. All four benchmark runs executed the same 2,087 Rust tests. The round-1 planted failure in `crates/docket-cli/tests/discovery.rs` returned 101 and stopped before `deny`. It logged `test 2s` and `total 78s (including slot wait)`. The test passed after the assertion was restored. The worktree retains `.pi/nwi51/planted-gate.log` and `.pi/nwi51/green-targeted.log`.

## Proposed fix-round targeted check

In the dispatch fix-round brief, before `closeout.py gate`, run the known failing test by exact name in the build worktree. The round-1 planted test went red and then green with:

```sh
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 INSTA_UPDATE=no /usr/sbin/mise exec -- cargo test --locked -p docket-cli --test discovery tests::skill_workflow_in_a_fresh_checkout -- --exact
```

A preflight pass does not replace the recorded full gate. No skills files changed. Capturing timing for receipts is still a skills follow-up: `closeout.py` prints slot progress live, does not copy it into failure logs, and does not retain stderr for successful gates.

## Review notes

- **Standards: Ready.** Reviewed the four code files against brief base `9da5efc5811d919e5dd25fa582dfe23b8ec46847` and isolated the ticket delta against incoming main `7a422b75ccd0770afece2a6110f3cbfde73ea1b8`. `git diff --check` against incoming main passed. The brief-base diff still shows two inherited Markdown trailing-whitespace lines, at `builds/docket-gi0/report-r2.md:13` and `builds/docket-p9m.19.15/report.md:29`. `docket check` reported valid with zero errors and warnings for other tickets. No unrelated main changes were re-reviewed.
- **Spec: Ready for the conflict resolution.** The gate still calls all eight checks in the same order. The test optimization is unchanged. The total timing hunk adds three lines in `scripts/gate_slot.py:157–165`; it does not change queue policy or the admission wire format. The performance target miss and the skills follow-up remain as recorded above.
- **Risk: Ready for the conflict resolution.** The real subprocess tests verify slot progress precedes `acquired` and check output, then the total appears on stderr. Dispatch observed `gate: slot 1 of 3 after 0s wait` live. Its failure log preserved the total and the Rust failure status. The final full gate is not green; native macOS Rust execution and controlled cold-cache performance remain unverified.

## Final gate blocked on incoming main

Ran once at `3902396ab7797e08e51906643265944128daf657` in Herdr terminal `t7fv`:

```sh
cd ~/dev/utils/docket
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.51 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

`check_gate docket-nwi.51: ok`. The single listed gate command, `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`, returned 101. Closeout exited 1 and left no passing receipt. [Gate log](gate-fail-2.log):

```text
gate: fmt 5s
gate: clippy 33s
[...]
error: test failed, to rerun pass `-p docket-window --lib`
gate: test 666s
gate: total 704s (including slot wait)
```

The failures were `input_tests::pull_buttons::fitted::pull_card_ends_one_padding_below_its_content` and `input_tests::wake::send_back::send_back_reaches_local_coordinator_when_an_unrelated_terminal_exits`. The coordinator confirmed these were failures on the pinned main and that #563 fixed them. At the coordinator's direction, I stopped focused reproduction in my terminal `t7h0` without using its results. The coordinator will pick up fixed main and rerun the gate at publish. No test-agent terminals were started.
