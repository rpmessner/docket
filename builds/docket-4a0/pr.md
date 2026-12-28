## Summary

Tickets: docket-4a0

Gate slots 2 and 3 now open from real processor use (`/proc/stat` over the queue poll), not the load average. Low-priority (nice) time and I/O wait count as taken. Each extra gate reserves three cores, matching the gate's job caps, and one idle core must be left over. Memory pressure keeps extra slots shut, a just-opened slot reserves its room before the next opens, lane 1 always works, arrival order is kept, and without `/proc` the old load rule applies. `DOCKET_GATE_SLOTS` and `nice -n 19` are unchanged.

- `scripts/gate_slot.py` uses `/proc/stat` deltas across the two-second queue poll. Nice time counts as busy, as does I/O wait. Each extra gate needs five idle cores. Memory stalls at or above 1% over PSI's 10-second window block extra admissions. Without PSI, at least 10% of RAM must be `MemAvailable`.
- A newly held lane reserves five cores until its work has had time to enter the sample. Admission and the reservation share the existing queue mutex. Lane 1 still starts when free, FIFO still decides which gate gets a turn, and a platform without `/proc/stat` still uses load average. The default caps at three lanes. The explicit `DOCKET_GATE_SLOTS` override and `nice -n 19` invocation are unchanged.
- `scripts/test_gate_slot.py` and `scripts/fixtures/gate-proc/` cover the policy with fixture counters and scratch locks. No CLI or admission-message changes. These are the only changed paths under protected `scripts/`.

Round 2: `scripts/gate_slot.py` now reserves three cores per gate, down from five. The standard gate invocation caps compiler jobs and Rust test threads at three. Gate receipts measure elapsed time, not CPU time, so the estimate comes from the job caps. Five cores still size the default slot count. They no longer decide whether a free lane has enough CPU to start.

Every optional admission leaves one measured idle core after reservations. Lane 2 can start with four idle cores when no recent gate needs to be counted. Starting two additional gates on the same reading requires seven. Nice time still counts as taken. Memory pressure, the reservation window, lane 1, FIFO, the legacy load fallback, and gate priority are unchanged.

## Try it

With several gates queued and a game open, `scripts/gate_slot.py` should let a second gate start when about four cores are idle, even with the load average above the core count. Replay the busy hour:

```sh
PYTHONDONTWRITEBYTECODE=1 PYTHONPATH=scripts python3 /var/tmp/docket-4a0-gate-lanes/replay.py /var/tmp/docket-4a0-gate-lanes/samples.jsonl --complete
```

## Evidence

With the round 1 code, `test_four_idle_cores_allow_a_second_lane_despite_high_load` refused lane 2 at load 20.9 and four idle cores. The updated reservation test refused lane 3 with seven idle cores and one recent gate. The real-lock test also refused a free lane with 4.5 idle cores even after the recent holder released its lock. All three passed after the change. An in-memory mutation that removed the one-core margin failed the near-saturation test.

`nice -n 19 env PYTHONDONTWRITEBYTECODE=1 python3 -m unittest discover -s scripts -p 'test_*.py'` passed all 113 tests. The diff against the brief's base passed `git diff --check`. `docket check` reported no validation errors and existing ticket warnings.

### Same busy hour, revised reserve

Each pair is old load-only allowance / round 2 allowance. The calculation assumes lane 1 is already running and the other locks are free. It reserves CPU for each additional start on the same reading. These figures are not counts of gates actually running.

| Minutes (EST), Dec 27 | One value per minute, old/new |
| --- | --- |
| 17:10 to 17:19 | `1/1 1/2 1/2 3/2 3/1 1/1 1/1 1/1 1/1 1/1` |
| 17:20 to 17:29 | `1/1 1/1 1/1 1/1 1/1 1/2 1/1 1/1 1/1 1/1` |
| 17:30 to 17:39 | `1/1 1/1 1/1 1/1 1/1 1/1 1/1 1/1 1/1 1/1` |
| 17:40 to 17:49 | `1/1 1/3 3/1 1/1 1/2 1/2 1/1 1/2 3/2 3/3` |
| 17:50 to 17:59 | `1/1 1/1 1/1 1/1 1/1 1/1 3/2 3/2 3/1 3/2` |
| 18:00 to 18:09 | `1/2 1/1 1/1 1/2 3/2 3/3 3/1 3/2 3/2 3/2` |

| Rule | One lane | Two lanes | Three lanes |
| --- | ---: | ---: | ---: |
| Old load average | 45 | 0 | 15 |
| Round 1, five-core reserve | 46 | 14 | 0 |
| Round 2, three-core reserve with one core spare | 40 | 17 | 3 |

The one-core margin caps the replay at two lanes at 17:44 and 17:47. Two starts on those readings would have left 0.72 and 0.01 idle cores, respectively. The three readings that allow all three lanes leave 2.91, 1.90, and 1.65 idle cores after both reservations. With observed queue lengths and held locks included, the old rule still makes zero additional starts on these snapshots and both revised rules make two. The samples are one minute apart, so the replay does not measure wait savings or starts between samples.

Re-run from the worktree with:

```sh
PYTHONDONTWRITEBYTECODE=1 PYTHONPATH=scripts python3 /var/tmp/docket-4a0-gate-lanes/replay.py /var/tmp/docket-4a0-gate-lanes/samples.jsonl --complete
```

The two round outputs are `/var/tmp/docket-4a0-gate-lanes/replay.csv` and `/var/tmp/docket-4a0-gate-lanes/replay-r2.csv`. The zero-margin comparison is `replay-no-spare.csv` in the same directory.

### Recorded gate

Ran unchanged from `~/dev/utils/docket` in Herdr terminal `t9zd`:

```sh
timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-4a0 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

The receipt in `~/dev/utils/docket/builds/docket-4a0/gates.json` records `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`, exit 0, and tip `b89689de5387a0a68d3d36fe79e99e58ea6ec650`. Closeout recorded the newer local tracking base `a6c92f2087c5ac5d84843487ad8527c605689e26`. The worktree branch did not move during the gate. Review used the brief's pinned base `02e88714d4faddf3f32f05234f6a55849075099d`.

```text
gate: waiting for one of 3 gate slots (queue position 2)
gate: waiting for one of 3 gate slots (queue position 1)
gate: slot 3 of 3 after 136s wait
gate: fmt 3s
gate: clippy 1s
gate: no-desktop 0s
gate: test 573s
gate: deny 1s
gate: lint-floor 0s
gate: guard-text 1s
gate: script-tests 30s
gate: mac-tests 0s
gate: total 746s (including slot wait)
gates fix/docket-4a0-gate-lanes: ok
```

## Merge Danger

**Door:** two-way

**Blast Radius:** small

Only when extra gate slots open changes. Lane 1, arrival order and gate priority are unchanged, and a machine without `/proc` keeps today's rule. The worst case is a third gate starting on a busy reading; the one-core margin and memory check guard against that.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
