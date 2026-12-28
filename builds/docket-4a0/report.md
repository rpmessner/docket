# docket-4a0 build report

Commit `a337d02de7b622294672bf9eb1c786c32ad0b097`, based on `02e88714d4faddf3f32f05234f6a55849075099d`. The worktree is clean. No push or merge.

## What changed

- `scripts/gate_slot.py` uses `/proc/stat` deltas across the two-second queue poll. Nice time counts as busy, as does I/O wait. Each extra gate needs five idle cores. Memory stalls at or above 1% over PSI's 10-second window block extra admissions. Without PSI, at least 10% of RAM must be `MemAvailable`.
- A newly held lane reserves five cores until its work has had time to enter the sample. Admission and the reservation share the existing queue mutex. Lane 1 still starts when free, FIFO still decides which gate gets a turn, and a platform without `/proc/stat` still uses load average. The default caps at three lanes. The explicit `DOCKET_GATE_SLOTS` override and `nice -n 19` invocation are unchanged.
- `scripts/test_gate_slot.py` and `scripts/fixtures/gate-proc/` cover the policy with fixture counters and scratch locks. No CLI or admission-message changes. These are the only changed paths under protected `scripts/`.

## Verification

The original launcher reproduction used load 20.9, 16 cores, 41% idle CPU, and lane 1 held in a scratch directory. Before the fix it failed with `the second lane stayed shut at load 20.9 with 41% idle`. After the fix it acquired lane 2. The PSI refusal, recent reservation, and three-lane default assertions were red before their respective changes. In-memory mutations also made the tests fail when nice time counted as idle, memory checks were ignored, recent held lanes did not reserve capacity, lane 1 could be refused, or the legacy fallback was disabled. The existing FIFO subprocess test, which stops the older waiters and lets the tail try first, still passes.

- `nice -n 19 env PYTHONDONTWRITEBYTECODE=1 python3 -m unittest discover -s scripts -p test_gate_slot.py -v`: 21 passed.
- `nice -n 19 env PYTHONDONTWRITEBYTECODE=1 python3 -m unittest discover -s scripts -p 'test_*.py'`: 111 passed.
- `docket check` in the main checkout: valid, no errors. The command reported existing ticket warnings. `git diff --check` against the base was clean.

### Busy-hour replay

The read-only sampler recorded a two-second CPU delta, load, memory, and live gate locks once per minute for one hour on December 27, 2026. A queue was present in 53 of 60 snapshots. The sampler did not touch gate locks. The required final gate joined the normal queue during this hour and is part of the observed load.

The table gives the lane allowance on one reading, assuming lane 1 is running and the higher locks are free. The new rule reserves room for each new start before counting the next. These are admission decisions, not running-gate totals. Neither rule stops an already-running gate.

| Minutes (EST) | One value per minute, old/new |
| --- | --- |
| 17:10 to 17:19 | `1/1 1/1 1/2 3/2 3/1 1/1 1/1 1/1 1/1 1/1` |
| 17:20 to 17:29 | `1/1 1/1 1/1 1/1 1/1 1/2 1/1 1/1 1/1 1/1` |
| 17:30 to 17:39 | `1/1 1/1 1/1 1/1 1/1 1/1 1/1 1/1 1/1 1/1` |
| 17:40 to 17:49 | `1/1 1/2 3/1 1/1 1/2 1/2 1/1 1/2 3/1 3/2` |
| 17:50 to 17:59 | `1/1 1/1 1/1 1/1 1/1 1/1 3/1 3/1 3/1 3/2` |
| 18:00 to 18:09 | `1/2 1/1 1/1 1/2 3/2 3/2 3/1 3/2 3/1 3/1` |

The old rule allowed one lane in 45 samples and three in 15. The new rule allowed one in 46, two in 14, and three in none. It opened a second lane on eight readings the old rule would have limited to one. It also refused to open at least one extra lane on all 15 readings where the old rule would have allowed three. With actual live occupancy and waiters included, the old rule would have made no additional starts in these snapshots. The new rule would have made two: 17:25 with load 17.99 and 5.59 idle cores, and 17:45 with load 17.28 and 5.50 idle cores. This replay does not estimate queue wait savings or starts between snapshots.

Raw samples, replay code, and CSV are under `/var/tmp/docket-4a0-gate-lanes/`. To re-run the comparison from the worktree:

```sh
PYTHONDONTWRITEBYTECODE=1 PYTHONPATH=scripts python3 /var/tmp/docket-4a0-gate-lanes/replay.py /var/tmp/docket-4a0-gate-lanes/samples.jsonl --complete
```

### Recorded gate

Ran from `~/dev/utils/docket` in Herdr terminal `t9ym`:

```sh
timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-4a0 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

The only recorded gate command was `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. It exited 0 on `a337d02de7b622294672bf9eb1c786c32ad0b097`. It reached queue positions 4, 3, 2, and 1, then acquired lane 2 of 3 after 806 seconds. Total was 1,677 seconds. The receipt is `~/dev/utils/docket/builds/docket-4a0/gates.json`.

```text
gate: fmt 3s
gate: clippy 82s
gate: no-desktop 31s
gate: test 722s
gate: deny 1s
gate: lint-floor 0s
gate: guard-text 1s
gate: script-tests 31s
gate: mac-tests 0s
gate: total 1677s (including slot wait)
gates fix/docket-4a0-gate-lanes: ok
```

Earlier receipts show why wait and work were reported separately. `docket-n0r.16` recorded 801 seconds in checks out of 3,728 total. `docket-nwi.69` recorded 925 out of 4,981. These are examples, not a matched timing comparison.

## Review notes

- **Standards:** Ready. Kept the existing FIFO workflow and put the new policy in the pure `usable`, `idle_cores`, and `memory_headroom` functions. No important findings. `AGENTS.md` still describes the old load rule. The brief limited changes to Python and fixtures, so the guidance update is left to the coordinator.
- **Spec:** Ready. The launcher reproduction, synthetic tests, busy-hour replay, and recorded gate cover the admission checklist. The three-lane ceiling applies to the default. The explicit override remains compatible. No user-facing change. Desktop responsiveness in the game was not measured, and the no-`/proc` fallback was verified with a scratch fixture rather than on macOS.
- **Risk:** Ready. Queue order and exclusivity still depend on the same `flock` files and mutex. Real subprocess tests verify FIFO, dead-waiter cleanup, admission messages, and lock release. The recent-lock test verifies that a freed lock stops reserving capacity even with a fresh timestamp. Older scripts do not stamp the lock when they acquire a lane, so an old gate that just started may be missing from the reservation until its CPU use enters the sample. Older scripts and new scripts still share locks and cannot acquire the same lane. No deployment or mixed-version stress test was run.

No remaining build checks. Terminals `t9yg` (sampler) and `t9ym` (gate) both exited 0. No interactive test sessions or previews were started.
