# docket-ngi report: shorten builds' wait on the shared gate lock

Worktree ~/dev/utils/gatewait, branch perf/docket-ngi-gate-wait, base 5cf1ebd3.
Status: complete on this branch. The wait drops for real builds only after the brief template
change proposed below, because today's outer `flock …/gate.lock` still serialises every gate.

## What changed

- `f2bd59f0` Run gates in a few machine-wide slots and time each step. Owner approved this as
  docket-q-ad4bd1d1c4e9aa3e, fingerprint 5383f962…; committed exactly as staged.
  - `scripts/gate.sh`: unless `DOCKET_GATE_SLOT` is set, it re-runs itself under
    `scripts/gate_slot.py`. It then runs the same eight checks in the same order, each wrapped
    in `step`, which prints `gate: <step> <s>s` to stderr. No check was dropped, skipped or weakened.
  - `scripts/gate_slot.py`: takes one of N flock slots in `/tmp/docket-gate-<uid>/slot-<i>.lock`.
    N = CPUs // 5, which is 3 on this 16-core machine; `DOCKET_GATE_SLOTS` overrides it.
    Slot 0 is always usable. Slots 1 and up are used only while the one-minute load average is
    below the CPU count. It polls every 2 s and prints `gate: waiting…` and
    `gate: slot i of N after Xs wait`, so gate logs now record the wait. It runs the gate as a
    child process, passes on SIGINT, SIGTERM and SIGHUP, and returns the gate's exit code
    (128+signal if the gate was killed). The lock is not passed to the gate's own processes,
    so a leftover test process cannot keep a slot.
  - `scripts/test_gate_slot.py` (8 tests, run by the gate's script-tests step): slot count and
    override, the load rule, a second gate taking the next slot, a busy machine waiting for
    slot 0, exit code and `DOCKET_GATE_SLOT`, usage refusal, and one slot running gates one at
    a time with SIGTERM reaching the gate itself. A mutation check confirmed the last test
    fails when signals stop being passed on.
- `c6ff3436` AGENTS.md: a short paragraph on gate slots under Rust gate.

## Evidence

The scripts and data are in `builds/docket-ngi/evidence/` in the main checkout:
`gate_wait.py`, `before.json`, `replay.py`, `replay-all.txt`, `replay-skip-overnight.txt`,
`solo-1.log`, `conc{1,2,3}-*.log` and `load-*.log`.

### Before: today's wait, from real records

`gate_wait.py` rebuilds every hold of `scratchpad/gate.lock` from session logs: 148 from Pi,
36 from Claude Code (including subagents) and 92 from agy background tasks, 276 in all.
31 backgrounded calls with no observable end are dropped. A call's wait is the time until the
earlier holders ended, clamped to its own duration, as in the baseline note's method.

| Measure | Median | p90 | Worst |
|---|---|---|---|
| Wait per final `closeout.py gate` call (n=236) | 8.0m | 23.9m | 662.6m |
| Gate run per final gate | 4.2m | 6.8m | n/a |
| Total wait per build, summed over its gate calls (n=59) | 24.8m | 73.5m | 167.9m |

- docket-iw7's total wait is 73.5m, which matches the baseline's 73 minutes.
- 12-19 alone: median wait 11.4m against a median run of 5.6m.
- The 662-minute worst case: agy docket-xg4.23 ran `flock gate.lock python3 closeout.py gate …`
  with no `timeout`. Its gate held the lock for 11h22m overnight (12-18 04:20 to 15:42 UTC) and
  then failed `tests::host_protocol_stays_in_forge`. Three agy gates waited behind it for about
  11 hours. The total-wait row above leaves that night out; with it included, the median is
  28.2m and the worst is 722.4m.
- Waits inside closeout.py: the `gate` plan holds `git_lock` only during `check_gate`, and
  `execute` closes the checkout phase before `gates`. Gate runs therefore do not wait on the
  main checkout; that lock is held for seconds, not minutes.

### Where gate time goes (step times, this machine)

Solo run, warm (`solo-1.log`): fmt 1s, clippy 0s, test 276s, deny 1s, lint-floor 0s,
guard-text 1s, script-tests 0s, mac-tests 1s.

- Almost all of the test step is the docket-window unit tests: 831 tests in 197s inside the
  gate, and 213s run alone. Run alone, they used 8m05s user + 1m43s sys over 3m34s of wall time,
  about 2.8 cores with 3 test threads.
- Compiles are already cheap. `~/.cargo/config.toml` sets `rustc-wrapper = "sccache"` (75% hit
  rate). This fresh worktree compiled clippy plus test binaries in 1m41s, and a fresh target dir
  in 132–138s. Recent gate-fail logs show test compiles of 0.2–57s. A shared target dir or
  sccache would therefore win little, and a shared target would add cargo lock contention
  between gates. I did not change either.

### Concurrent runs, with load

Each gate used its own target dir (`target`, `target/alt-b`, `target/alt-c`) to stand in for
separate worktrees. Every run was `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3
scripts/gate.sh` and passed. All of them ran under the shared gate.lock so no build's gate
landed on top. The machine had about 5 load from other builds.

| Gates at once | Wall time per gate | load1 median | load1 max | CPU idle |
|---|---|---|---|---|
| 1 | 280s | 6.2 | 8.8 | n/a |
| 2 | 302–303s | 9.6 | 12.0 | n/a |
| 3 | 348–353s | 12.1 | 13.4 | about 15–25% at peak |

### After: replay of the same 276 recorded holds through N slots

`replay.py` feeds each call in at its recorded start, needing its recorded run time. Running
gates slow each other by the measured factors (1, 1.08, 1.26). A call that gave up while
waiting leaves at its recorded duration. Replaying with N=1 reproduces the recorded waits
exactly, which checks the model.

| | Final-gate wait median | p90 | Worst | Total wait per build median | Worst build | docket-iw7 |
|---|---|---|---|---|---|---|
| Before (recorded, N=1) | 8.0m | 23.9m | 662.6m | 24.8m* | 167.9m* | 73.5m |
| N=2 | 0.0m | 5.3m | 16.7m | 0.2m* | 23.1m* | 9.2m |
| N=3 (this machine's default) | 0.0m | 0.2m | 13.9m | 0.0m* | 14.9m* | 1.4m |

\* Leaving out the overnight 11h hold. With it included, N=3 gives a median of 0.0m and a
worst build of 19.0m: the hung gate occupies one slot and the other gates pass it.

Gate run time rises from 280s alone to at most 352s with three at once (+26%). The median
build stops waiting at all, so it still gets its result 6–8 minutes sooner.

### Final gate

From the main checkout, under the shared lock:

```
flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-ngi --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
check_gate docket-ngi: ok
gates perf/docket-ngi-gate-wait: ok
exit 0, wall 353s
```

Recorded gates after the final commit, with `~/dev/utils/skills/skills/dispatch/scripts/closeout.py`:
- Gate list: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`
- Passing HEAD: `c6ff343670dfa6b67a7624543dd1bebdc21a572f`
- `builds/docket-ngi/gates.json` has tip c6ff3436 and base 550e856a.

Integration-tip clippy fix: I did not merge the integration tip, so I did not make the
capacity.rs `BTreeMap` edit. Per your instruction, that edit belongs to whoever merges 550e856a.

## Proposals: not edited here

1. **Brief template gate line.** This is the change that makes builds faster. Replace

   `flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate <id> --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`

   with

   `timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate <id> --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`

   Apply it only after this branch reaches the checkouts builds gate from; a build branch
   without the new gate.sh would otherwise gate unthrottled. Both lines are safe in the
   meantime: with the old line, the outer lock still serialises everything and the inner slot
   is a no-op. Keep `timeout 3600` on every line: the 11h hold came from a line without it.
   Also update the agy prompt prose ("run every full gate … under flock …/gate.lock") the same
   way, for docket gates.
2. **closeout.py:** no change needed. Gates already run outside the checkout lock.
   `run_gates` keeps its per-gate timeout (DEFAULT_GATE_TIMEOUT 1800s).
3. **dispatch:** none.

## Review (code-review, this session, diff 5cf1ebd3..c6ff3436)

**Standards: no open findings.**
- Fixed before approval: the Python files used single quotes and lacked a shebang. They now
  match the repo's scripts (double quotes, `#!/usr/bin/env python3`).
- Fixed before approval: the re-exec used `$0`, which broke when the gate was called through a
  relative path from another folder. It now re-runs `bash scripts/gate.sh` after the `cd`;
  verified from `crates/`.
- `step` keeps `set -e`: a failing check still stops the gate. Verified with a probe.

**Spec (docket-ngi): met.**
- Wait was measured from records, before and after on the same set by replay: the median and
  worst both drop.
- Every gate still runs all eight checks.
- Load stays bounded: nice and CARGO_BUILD_JOBS are kept, N is capped and only slot 0 ignores
  load. Load during the concurrent runs is reported above.

**Risk (concurrency and shared config): no Critical or Important findings.** Open Minor items:
- Slots are taken by polling, not first come first served. Starvation is possible in principle
  but unlikely with 3 slots and the observed arrival rate.
- The lock folder is per uid. If builds ever run as a separate agent user, each user gets its
  own N slots.
- The load rule reads the one-minute average, so it reacts within about a minute.
- During rollout, gates run from an old gate.sh skip the slots. That only matters once the
  outer flock is gone, hence the ordering note in proposal 1.

## Not verified

- No real build has gated without the outer flock yet, so the "after" wait is a replay of
  recorded arrivals using measured slowdown factors, not an observed after-cohort.
  The new `gate: slot … after Xs wait` lines will give the observed figure.
- The replay assumes arrivals don't change; faster gates could change when builds gate.
- Waits from sessions not in these logs (work_mac, earlier pruned sessions) are not counted.

## Discovered work, for the coordinator to file

- docket-xg4.23 gate-fail-1: a gate hung for 11h and then failed
  `tests::host_protocol_stays_in_forge`. Worth checking whether that test can hang.
- The docket-window unit tests are about 70% of every gate (831 tests, about 2.8 cores for
  about 3.5 min). Speeding up the slowest ones is the next lever on gate run time.

## Scratch terminals

None started.

## Update: merged integration tip 8d8483a8

- `af30cd4c` merges origin/feat/docket-dnc.37.3-split-desk (8d8483a8) with no conflicts.
  scripts/ is unchanged by the merge; it still matches the approved f2bd59f0.
- Clippy at the merged tip flagged the three unused_qualifications in
  crates/docket-cli/src/capacity.rs (lines 41, 54, 60). Fixed exactly as instructed in
  `c6459703 fix(cli): drop redundant BTreeMap paths in capacity`. The serde
  skip_serializing_if string is untouched.
- Final gate re-run from the main checkout under the shared lock:
  `check_gate docket-ngi: ok` / `gates perf/docket-ngi-gate-wait: ok`, exit 0, wall 470s.
  gates.json: base 8d8483a8, tip `c64597038a4e0ec9d8255a8f9e04b189834689ae`.
- Passing HEAD is now c64597038a4e0ec9d8255a8f9e04b189834689ae, with the same single gate command.
