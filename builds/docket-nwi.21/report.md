# docket-nwi.21: slot-wait report from the wait history

Status: **done**. Implementation is committed, the integration tip is merged, and the closeout gate passes at HEAD `456e45b3`.

Worktree: `~/dev/utils/waitreport`, branch `feat/docket-nwi.21-wait-report`.

## What changed

- **History line** (`crates/docket-core/src/slots/history.rs`): `WaitLine` gains `total: Option<usize>`, additive, `serde(default)`, skipped when absent. Granted lines now carry the machine's total at grant time. Lines written before this change lack it.
- **Grant writer** (`slots/reading.rs`): `grant()` sets `total` from `settings.total`.
- **Report** (`crates/docket-core/src/slots/report.rs`): pure, no IO, no clock. Reads only history lines.
- **CLI** (`crates/docket-cli/src/wait_report.rs`, `catalog.rs`, `main.rs`, `args/tests.rs`): `docket capacity report [--json]`. Dispatched before repository discovery, so it works outside any repo and after close.

Commits:
- `a640d907` feat(capacity): slot-wait report from the wait history (core, history `total`)
- `4fc78405` feat(capacity): docket capacity report [--json] (CLI)
- `456e45b3` merge of `origin/feat/docket-dnc.37.3-split-desk` (the integration tip, per the coordinator; no conflicts). Gate HEAD.

## Measures (defined in code comments and help text)

- **Slot wait**: from a job entering the line (startable, waiting, lapsed) to its grant. Per project and job kind.
- **Go to start**: from the started line's `go_at` to its `at`. Per project and job kind. Later rounds on a ticket rank with the same Go time, so their figure runs from that Go.
- **Idle minutes**: minutes with a free slot while some job waited. A slot is free when fewer tickets hold one than the total. The total is the one on the latest granted line that has it.
- **Unmeasured minutes**: minutes with a job waiting and no total recorded yet. Reported separately, never counted as idle.
- **Median**: middle value, or the mean of the two middle values (rounded down to the second). **p90**: nearest rank, position ceil(0.9 × n).

## Evidence

Fixture test (`cargo test -p docket-core --lib slots::report`, 4 passed). Hand count from the fixture comments:

| project | job | waits | wait median / p90 | starts | Go→start median / p90 |
| --- | --- | --- | --- | --- | --- |
| docket | new | 4 min, 1 min → 2 | 2.5 / 4.0 min | 5, 8 min → 2 | 6.5 / 8.0 min |
| docket | resume | 5 min → 1 | 5.0 / 5.0 min | 34 min → 1 | 34.0 / 34.0 min |
| skills | new | 4 min → 1 | 4.0 / 4.0 min | 10 min → 1 | 10.0 / 10.0 min |

Idle 7 min; unmeasured 4 min. Both match the hand count.

Also tested: a granted line without a total counts as unmeasured, not idle; odd-count stats; an empty history.

CLI probe on a fixture history at `/tmp/nwi21-probe/docket/wait-history.jsonl` (`XDG_DATA_HOME=/tmp/nwi21-probe`), run from `/tmp`:

```
Project      Job           Waits Wait med Wait p90   Starts Go→start med      p90
docket       new               2      2.5      4.0        2          6.5      8.0
docket       resume            1      5.0      5.0        1         34.0     34.0
skills       new               1      4.0      4.0        1         10.0     10.0
Idle with work waiting: 7.0 min. Unmeasured (no total recorded yet): 4.0 min.
```

- `--json` gives the same numbers in seconds.
- An empty data folder prints "No slot waits in the wait history yet."
- A torn last line is skipped.
- Piped stdout is JSON, which is the repo's convention. The table appears on a terminal.
- A read-only run against the live `~/.local/share/docket/wait-history.jsonl` works. Its 129.3 min unmeasured is expected: the existing granted lines have no total.

## Review (code-review, run in-session)

- **Standards:** clippy with `-D warnings` on `docket-core` and `docket-cli`, tests included, is clean. Fixed in this build: `arithmetic_side_effects` and `indexing_slicing` in the stat code, and the `read` fn's 100-line limit (dispatch moved to the caller). `cargo fmt --check` is clean.
- **Spec:** every acceptance bullet is met. The hand-count fixture passes. The report reads only the history: `report.rs` imports nothing else, and `wait_report.rs` reads only `data_dir()` and `History`.
- **Risk, persistence and wire format:** the history gains an additive `total` field on granted lines. `WaitLine` has no `deny_unknown_fields`, so older binaries ignore it. Old lines load with `total: None`.
- **Risk, concurrency:** the report takes no machine lock. It reads a snapshot, and a line caught mid-write is skipped as a torn line. The effect is one missing sample, never a wrong number. Open and accepted.
- **Risk, public API:** one new CLI subcommand, documented in the catalog and covered by the args parser test.
- **Open findings:** none in the diff.

## Final gate

- **Passing HEAD:** `456e45b3`.
- **Command:** run from the main checkout root, as the guard requires. It runs in this worktree:
  `cd ~/dev/utils/docket && python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.21 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`
- **Result:** `check_gate docket-nwi.21: ok`, `gates feat/docket-nwi.21-wait-report: ok`. Log: `/tmp/nwi21-closeout2.log`.
- **Earlier red run (pre-merge base `775bfab0`):** the same test, `revision_probe`, failed. The base predates #411, which taught docket the `review` question kind; the main checkout's question files now use it. The merge fixed it. The test is not changed here; the coordinator is filing its hermeticity as a ticket.
- **Refused:** running the closeout gate from this worktree was refused with `run at the root of the main checkout`.

## Try it

Not a user-facing window and no browser check. The brief has no design or browser work. There is no preview, owner, URL or walkthrough. Try the CLI from any directory:

```
docket capacity report
docket capacity report --json
```

Use a terminal for the table. Piped output is JSON.

## Remaining work

1. Discovered work for the coordinator to file: `tests/revision_probe.rs` depends on the live question files of the `docket` checkout. It should run in a sandboxed repo. The coordinator is filing this.
2. Nothing else. The merge is done; a full gate run is green.

No test sessions or terminals were started by this build, so there is nothing to `hc kill`.
