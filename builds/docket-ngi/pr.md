## Summary

Tickets: docket-ngi
Design: None: nothing a user sees changes.

Gates run in a few machine-wide slots instead of queuing on one lock, and print how long each check took. You approved the scripts/ change as docket-q-ad4bd1d1c4e9aa3e (fingerprint 5383f962…), and it is committed exactly as staged.

```diff
 scripts/gate.sh
+  unless DOCKET_GATE_SLOT is set: re-run self under scripts/gate_slot.py
-  fmt; clippy; test; deny; lint-floor; guard-text; script-tests; mac-tests
+  step fmt …; step clippy …; … same eight checks, same order   # stderr: gate: <step> <s>s
+scripts/gate_slot.py
+  N = CPUs // 5 (3 here; DOCKET_GATE_SLOTS overrides)
+  slot 0 always usable; slots 1+ only while load1 < CPUs
+  flock /tmp/docket-gate-<uid>/slot-<i>.lock, run the gate as a child, pass signals, return its exit code
```

## Evidence

- **Before**, from 276 recorded holds of the shared gate lock:
  - median wait per final gate 8.0 min, p90 23.9 min;
  - median total wait per build 24.8 min;
  - docket-iw7 waited 73.5 min.
- **After**, replaying the same holds through 3 slots:
  - median wait 0, p90 0.2 min, worst 13.9 min;
  - docket-iw7 waits 1.4 min.

  Replaying with 1 slot reproduces the recorded waits exactly.
- **Cost**: three gates at once take 352 s each, against 280 s for one alone (+26%), with load around 12 on 16 cores.
- **Tests**: `scripts/test_gate_slot.py` has 8 tests, run by the gate's script-tests step. A mutation check confirmed the signal-passing test fails when signals stop being passed on.
- **Gate**: the full gate is recorded with closeout.

## Merge Danger

**Door:** two-way

**Blast Radius:** gate throughput

- **No speed-up until the briefs change.** Briefs still wrap gates in the shared `flock …/gate.lock`, which serialises everything. With the old line the inner slot does nothing. After this merges, the coordinator drops the outer flock from new briefs and keeps `timeout 3600`.
- **Old branches.** A build branch without this gate.sh would gate unthrottled once the outer lock is gone, so briefs switch only for branches that have merged this tip.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
