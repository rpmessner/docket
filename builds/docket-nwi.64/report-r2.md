# docket-nwi.64: merge round

Merged `origin/main` at `3b2a074c235abd938ca3ba306c6e18086bc645a3` into the feature branch. The merge commit is `ef621ef5b3721fba5c50055229abe4b1c32e8cd6`.

- `crates/docket-core/src/slots/history.rs`: kept docket-boo.1's `History::read_replay_passive` instead of keeping a second method with the same behavior.
- `crates/docket-core/src/slots/history/summary.rs`: kept docket-boo.1's shared `replay` function, `read_passive` entry point, and checkpoint write condition. Both conflicted files now match main exactly.
- `crates/docket-cli/src/wait_report.rs` and `crates/docket-core/tests/history_replay.rs`: pointed the report and its no-write test at `read_replay_passive`. The window, pooling logic, and tests for the report's figures are unchanged.

## Try it

```sh
~/dev/utils/docket-worktrees/docket-nwi.64-report-window/target/debug/docket \
  capacity report --since 2026-12-20T16:01:42Z \
  --until 2026-12-27T16:01:42Z --by-project --json
```

`--since` is inclusive; `--until` is exclusive. `--by-project` adds the `projects` array without changing `rows` or `idle`. Each project entry has a string `project` and three measures: `slot_wait`, `go_to_start`, and `first_go_to_start`. Each measure is `null` or an object with integer `count`, `median_secs`, and `p90_secs`. In the live-week report, docket's `slot_wait` is `{"count":414,"median_secs":28,"p90_secs":14530}`. No preview unit, database seed, walkthrough, or recording applies to this CLI check.

## Evidence

- All 8 report tests and all 4 history replay tests passed after the merge. The two report tests failed first in round one; see `report.md` for the RED output and the independent fixture projection.
- The rebuilt CLI's report on the original docket-nwi.22 snapshot matched round one's verified JSON byte for byte: all 24 job-kind rows, five project totals, and five first-start figures. Docket's figures include 514 starts, a Go-to-start p90 of 248,491 seconds, and a first-start p90 of 76,686 seconds across 120 first starts. The default JSON still matched the legacy binary byte for byte. The journal and checkpoint SHA-256 digests did not change.
- `docket check` returned `valid: true`. Logs and comparison output: `/var/tmp/docket-nwi.64-report-window/r2-focused.log` and `/var/tmp/docket-nwi.64-report-window/week-r2.json`.

## Review notes

- **Standards.** The resolution uses the existing passive replay entry point rather than giving identical behavior two names. Both conflicted files match main, and the full gate passed. No open findings.
- **Spec.** The feature retains carry-in, exclusive end, pooled project totals, and default output. The live-week replay and focused tests cover those requirements. No open findings.
- **Risk.** The report's warm read did not change either file's digest. The cold replay test still verifies that a journal above the checkpoint threshold does not create a cache. Slot allocation and the new shared ticket state are outside the feature diff. No open Critical or Important findings.

## Final gate

```sh
cd ~/dev/utils/docket
timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.64 \
  --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Terminal `t9k5` exited 0: `check_gate docket-nwi.64: ok` and `gates feat/docket-nwi.64-report-window: ok`. `~/dev/utils/docket/builds/docket-nwi.64/gates.json` records the passing command on `ef621ef5b3721fba5c50055229abe4b1c32e8cd6`. The workspace tests took 692 seconds. The full gate took 2,383 seconds including slot wait; cargo-deny passed.

No work remains in this round. The worktree is clean. Both round-two command terminals (`t9jz`, `t9k5`) exited. No child agents or windows were started.
