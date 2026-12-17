# docket-lqi.25 — slow Herdr snapshots

Commits `3b067be9b1cafbf13f52ea50a1b886b8639f2b13` and `7ba481c8120f78d34eb1e3613003d023a2ff68b0` on `fix/docket-lqi.25-slow-herdr`. Clean worktree. No push or PR.

The window now shares one passive Mac status check across history, listing and terminal reads. A stopped core fails before any ordinary command. Status has 1 s; each listing/get gets 500 ms and one 750 ms retry only on timeout. History and live scans have independent 2 s and 5 s caps. Incomplete live data is still rejected. Removed the test-only longer live budget.

## Round 2: terminal count and caller audit

Field correction from two Mac sessions: normal calls (get 6 ms, ls 16 ms, status 7 ms) add up across 22–23 terminals; the previous per-get probe and single 250 ms deadline account for failure without any individual slow call. The 240 ms case below is a stress test, not the measured Mac call cost.

`cargo test -p docket-core --locked --test herdr_snapshot -- --nocapture` with 10 ms sleep per fake call, one Mac probe asserted per snapshot. Timings from the instrumented run, rounded to ms:

| Live locals | snapshot | window_snapshot | coordinator_snapshot |
| --- | ---: | ---: | ---: |
| 25 | 302 | 345 | 345 |
| 50 | 579 | 624 | 623 |

Each saw the coordinator, all remaining builds and the final ticket. All six must finish under 3 s. No need to raise the 5 s live cap or 2 s history cap for these populations. Removed timing prints for lint; final focused test passed in 9.64 s.

Audit (paths relative to crates/*/src):
- `snapshot`: CLI capacity.rs:37, stalled.rs:152, output.rs:235, question.rs:45, remote.rs:134; core check, live_builds/live_tickets, link, repository actions, steps, remote outcomes and pulls; window wake.rs:552, wake/deferred.rs:173, questions and pulls. Includes Go notice route selection, not a change to actual delivery.
- `window_snapshot`: CLI main.rs:220 (`coordinator --json`), window model.rs:253, lib.rs:458, wake.rs:761, connection/global/start, core remote actions. `coordinator_snapshot`: strict remote reads, coordinator actions and notification. Both share the probe with coordinator_history and read live last.
- CLI stalled/board.rs:130 uses `stopped_addresses()` separately. Its remaining 250 ms deadline failed the 240 ms status + 240 ms list test with `Kind(TimedOut)`. Now uses the same probe and bounded read policy; regression verifies one status then one ls --all. Only `from_millis(250)` left is an unrelated CLI UI sleep.
- Grepped other reads: requester get (500 ms), label (2 s), send (75 s), machine list (2 s), far transport (15 s), machine add (20 s) are separate non-scan operations with their own limits. No mutation retries added. Per-caller coverage is by source trace plus workspace gate, not a separate 50-terminal E2E run in every UI.
- Missing labels on get 50 after a coordinator and 48 builds: all three snapshot APIs returned InvalidData, not a partial result. Failed history rejected for strict coordinator and stopped-address reads; optional window history still permits a complete live result. Existing Go wake, stalled board and unavailable fallback tests passed. Standards, spec and risk re-review: no outstanding critical/important issues. Only additional production change was the stopped-address deadline.

## Original stress-test evidence

`python3 target/repro.py` (local scratch harness): CLI built with `cargo build -p docket-cli --no-default-features --locked`, isolated HOME/config/repo, 12 fake local terminals, coordinator last. `docket coordinator --json` calls the window's `window_snapshot()` at `crates/docket-cli/src/main.rs:220`. Columns: delay seconds, elapsed seconds, route, invocation count.

```
Before 1f3b796e
0 0.013 {'source': 'own', 'address': 't12'} 15 calls
0.240 0.502 {'source': 'unreachable', 'reason': 'Herdr is unavailable'} 4 calls
After 3b067be9
0 0.013 {'source': 'own', 'address': 't12'} 15 calls
0.240 3.618 {'source': 'own', 'address': 't12'} 15 calls
```

The reported simultaneous CLI/window split did not reproduce at uniform 240 ms per command: both use the same path, and the CLI also timed out. The fast control resolved the address. The original two 250 ms scan deadlines explain the 502 ms failure even without Mac probes.

`cargo test -p docket-core --locked --test herdr_snapshot` with injected Mac policy: before `Err: Kind(TimedOut)` in 5.25 s despite the old fixture allowance; after `1 passed` in 5.36 s including slow success, stopped, hung and retry cases. Checked one probe, both history lists, t12, fresh refusal with no ordinary calls, hung probe under 2 s, and one retry without a second probe.

## Review notes against 1f3b796e262759a8baf5c5fbc0f505fea23f9df2

- Standards: no open findings. Private client, no new dependencies, no lint exceptions. Fixed the test module's cfg layout for Clippy.
- Spec: one status probe even on a hung probe; retries apply to reads only. History remains optional for the window and required for coordinator_snapshot. No routing, far lookup or UI changes. No open code findings.
- Risk: no persistent cache, parallel work, wire or public API changes. Existing graph fallback, Mac passive checks and slow-client wake tests passed. The check is point-in-time: the core could exit during a scan. Very large or slower listings can still exhaust the scan caps and return unavailable. Coordinate merge with docket-v2q.4 near the client selection in herdr.rs.
- Remaining: real work_mac CI and owner-approved install/replacement check not run here. Linux with injected Mac policy only. No scratch windows or terminals started.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0. Full log at final head in this worktree's `target/gate-round2.log`. Main checkout `docket check`: valid, errors [], existing ticket warnings.

```
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (1072 tests, 0 expectations)
Ran 10 tests in 0.254s
OK
Ran 23 tests in 0.004s
OK
```
