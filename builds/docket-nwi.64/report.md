# docket-nwi.64: bounded capacity report

`docket capacity report` now accepts independent RFC 3339 bounds: inclusive `--since` and exclusive `--until`. A wait counts when its grant lands in the window. A Go-to-start sample counts when its start lands in the window. Both keep their full duration, even if they began before `--since`. The report carries forward waits, occupied slots, and the latest recorded total. It clips idle time between observations to the window.

`--by-project` pools raw samples across job kinds before computing the median and nearest-rank p90. It also shows the first qualifying start per ticket, with both effective Go and start in range. A continued turn does not count as another start. The default still reports the whole log by project and job kind. The report writes neither the journal nor its derived checkpoint.

## Try it

From any directory, use the gated CLI binary:

```sh
~/dev/utils/docket-worktrees/docket-nwi.64-report-window/target/debug/docket \
  capacity report --since 2026-12-20T16:01:42Z \
  --until 2026-12-27T16:01:42Z --by-project --json
```

Look for `.projects[] | select(.project == "docket")`: 414 measured waits and a wait p90 of 14,530 seconds. Omit `--json` in a terminal for the table. This is a CLI check: there is no preview unit, database seed, walkthrough, or recording.

### JSON

The existing `rows` and `idle` fields are unchanged. `--by-project` adds `projects`, an array sorted by project. Each entry has `project` (string) and `slot_wait`, `go_to_start`, and `first_go_to_start`. Each measure is `null` when there are no samples, or an object with integer `count`, `median_secs`, and `p90_secs`. The following is one entry from the live-week report:

```json
{
  "project": "docket",
  "slot_wait": {"count": 414, "median_secs": 28, "p90_secs": 14530},
  "go_to_start": {"count": 514, "median_secs": 82162, "p90_secs": 248491},
  "first_go_to_start": {"count": 120, "median_secs": 40965, "p90_secs": 76686}
}
```

## Evidence

The original docket-nwi.22 snapshot has SHA-256 `136425aa5042690532fe6e974fc3196fddfdee44d39f0443678491cf80e34133`. On that snapshot, the gated binary reproduced all 24 job-kind rows and all five project totals and first-start figures in `notes/2026-12-27-check-build-slots-live-week.md`:

| Project | Waits | Wait median (s) | Wait p90 (s) | Starts | Go-to-start p90 (h) | First starts | First-start p90 (s) |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| docket | 414 | 28 | 14530 | 514 | 69.03 | 120 | 76686 |
| dot | 33 | 1 | 2597 | 33 | 17.36 | 18 | 33221 |
| fe | 157 | 0 | 23 | 146 | 49.90 | 21 | 134941 |
| fm | 67 | 2 | 3187 | 51 | 45.83 | 19 | 86953 |
| sk | 277 | 0 | 3656 | 252 | 44.50 | 119 | 78835 |

- RED: `cargo test -p docket-core --locked --lib slots::report::tests` failed the new window and default-selection tests on empty results from the stub. GREEN: all 8 report tests passed. The 20-event Rust fixture also matched the nwi.22 projection plus the legacy binary in all three modes, with only the fixture dates substituted in the script.
- The no-flags JSON was byte-for-byte identical to the legacy binary on the real snapshot. The default table was byte-for-byte identical on the populated fixture. The new binary created no cold checkpoint and left both warm file digests unchanged. The CLI accepted each bound on its own and rejected malformed, equal, and reversed bounds with exit 2.
- The history replay tests passed 4/4. The slot verifier passed 5 model searches and 4 CLI lock tests. `docket check` returned `valid: true` in the main checkout.
- Raw JSON and focused logs are in `/var/tmp/docket-nwi.64-report-window/` (`week-tip.json`, `fixture.json`, `red.log`, `focused.log`, `final-focused.log`).

## Review notes

- **Standards.** Moved the CLI option test out of the existing routing fixture after Clippy flagged the fixture's length. Warning-denied Clippy and the full gate pass. No open findings. No state machine change: reporting observes the existing event log and does not decide slot transitions.
- **Spec.** The pure fixture covers pre-window and in-window events, carry-in across both edges, pooling, exclusion of a grant exactly at the end, and only one qualifying start per ticket. The live comparison verifies the published figures. The nwi.22 note does not provide an idle target; clipped idle has its own fixture assertion. Slot ranking, limits, and protocol are outside this change.
- **Risk.** The no-flags CLI output matches the legacy binary and the gated binary does not mutate the journal or checkpoint. `projects` is opt-in; existing consumers need no change. Checkpoint reuse is still covered by cold and warm replay tests. No open Critical or Important findings. No desktop or browser change to check.

## Final gate

Feature commit `587ce78f87cf140cca1ed743122a1b2ff6591c54`. After the tip moved, the original gate in `t9cd` was stopped while queued. I merged the coordinator's supplied `origin/main` at `71098799036ce4fa26f92d0a0292c3457d3a91bd`, which includes the zbus fix. There were no code conflicts or changes to the feature files. Gated HEAD: `a5c24927b1696bd614be7a292e4f7ef496ae64e4`.

```sh
cd ~/dev/utils/docket
timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.64 \
  --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

`t9fr` exited 0: `check_gate docket-nwi.64: ok` and `gates feat/docket-nwi.64-report-window: ok`. The receipt at `~/dev/utils/docket/builds/docket-nwi.64/gates.json` pins the command and HEAD. Timings in seconds: fmt 3, Clippy 69, no-desktop 0, tests 854, cargo-deny 1, lint floor 0, text guard 1, script tests 28, mac tests 0. Total 1,988 seconds including slot wait.

No implementation work remains. No child agents or scratch windows were started. Build command terminals `t9bw`, `t9c1`, `t9c2`, `t9c4`, `t9c7`, `t9c9`, `t9cd`, `t9fr`, and `t9jf` have exited.
