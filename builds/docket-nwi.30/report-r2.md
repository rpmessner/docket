# docket-nwi.30: Slot rank conflict round

The full gate passed at `f428da1ca507d59580087143351c2a38f1bec705`. This head contains both requested main tips, `ebdd0dab` and `55b1b39a`. Nothing was pushed.

## Conflict resolution

- `crates/docket-cli/src/slots.rs` keeps the window's rank cache and the coordinator's uncached path. Main's owner-specified design input is part of the cache key. Main's notice callback still runs after the lock is released, and capacity evidence still appends under the lock after a successful read. A cache hit uses the same evidence with the current poll timestamp. It does not replay grants or notices.
- `crates/docket-core/src/slots/reading.rs` keeps main's rule that allows a concurrent roster update when the pull pins match. The roster freshness check uses the same five-minute constant as the cache deadline.
- `crates/docket-window/src/lib.rs` keeps main's Dock badge registration, initial slot loading state, and footer behavior. The poll carries its stateful slot reader between ticks. The second merge keeps main's `claimed.observe_window` passive read in that same poll.

Commits: `2bd1061e` merged `ebdd0dab`, `a432e342` merged `55b1b39a`, and `f428da1c` changed two test fixtures only. The original #485 dependency is already in main.

## Evidence

A recreated 6fl probe used private headless Sway, three Git repositories with 300 tickets total, 8.42 MB of wait history, and fake `gh` and `hc`. This run had no remote Herdr route and did not touch the owner's window.

- In a 25-second idle trace (`t5vp`), GDB hit `read_with_collisions` once during warmup. During the sample, the window recorded **8 capacity polls, 0 rank recomputations, 0 ticket-file opens, and 0 wait-history access events**. Capacity polls were counted from the journal; file events came from inotify.
- The two 65-second samples (`t5vt`) measured **17.243% background CPU with ranked slots on and 16.485% off**, a gap of **0.758 percentage points** of one core. Ranking on recorded 21 capacity polls, zero ticket-file opens, and zero wait-history access events. Both samples made three fake pull listings. CPU excludes the main thread and child processes. This is a same-build comparison, not a comparison of absolute CPU against the older fixture or a release benchmark.
- All nine focused slot tests passed at the merged head (`t5vd`) and again after the test-only follow-up (`t5x2`). They cover unchanged inputs; changes to tickets, holds, live builds, history, and limits; expiry of guaranteed and lent grants; and capacity journal timestamps on cache hits. The timestamp test failed before the fix (`t5v2`): the second read recorded delta `0` instead of `3`.

Reproduce from the worktree:

```sh
python3 /tmp/docket-nwi30-r2-probe.py target/debug/docket 25 --trace-rank
python3 /tmp/docket-nwi30-r2-probe.py target/debug/docket 65
python3 /tmp/docket-nwi30-r2-probe.py target/debug/docket 65 --off
```

The probe binary was built at `a432e342`. The final commit changes only tests. All private probe processes exited. A `/proc` check found no processes using a probe runtime directory. No preview units or Pi test sessions were started.

## Review notes

- **Standards.** Reviewed against the brief's base `40833877`, separating upstream commits from the change relative to the requested main tip `55b1b39a`. The window poll owns the cache, and core's existing state machines still own slot transitions. Fixed two Clippy warnings in the new telemetry test. No open Critical or Important findings.
- **Spec.** The running probe proves that the steady window reuses the rank while still recording capacity polls. The focused tests cover input changes and the exact expiry boundary. The window cadence, grant policy, and journal format are unchanged. No open Critical or Important findings.
- **Risk.** Reuse still requires the same locked history revision and fresh rank inputs, with no crossed deadline and no prior history lines to replay. The timestamp regression test checks that cache hits neither skip nor duplicate a poll timestamp. A private history-tail fixture failed when its simulated writer tried to reacquire the lock immediately under parallel tests. The failure reproduced in `t5wx`; the serial control passed 30 times in `t5x0`. A fork-to-exec probe showed why a descriptor can retain the lock after the parent's close. The fixture now uses the same bounded wait as a coordinator writer, and passed 40 parallel runs in `t5x2`. The window's no-wait policy is unchanged. No open Critical or Important findings.

Native macOS, release-build CPU, and an owner's desktop window were not tested. The gate metadata saw `origin/main` at `29730edb` by the time the gate ran. The verified head includes `55b1b39a`, the last main tip the coordinator asked to merge, not that newer tip.

## Final gate

```sh
cd ~/dev/utils/docket
timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.30 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

The coordinator extended the timeouts after the shared slot queue used the entire 3,300-second attempt without starting any checks. Two later queue-only attempts were stopped at the coordinator's request so docket-nwi.35 could go first. The initial gate's Clippy failure is in `gate-fail-1.log`; the queue-only timeout is in `gate-fail-2.log`.

`t636` exited `0`:

```text
check_gate docket-nwi.30: ok
gates fix/docket-nwi.30-rank-unchanged: ok
```

`gates.json` records the single gate command `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`, exit `0`, and the passing head `f428da1ca507d59580087143351c2a38f1bec705`. `docket check` returned `valid: true` with no errors. The worktree is clean.
