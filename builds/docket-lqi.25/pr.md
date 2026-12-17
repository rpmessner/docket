## Summary

Tickets: docket-lqi.25

Design: None: nothing a user sees changes.

On work_mac with about 23 terminals, every Herdr read failed: the window showed "Herdr is unavailable" on every project, `docket capacity` reported "running count unknown", and Go marks stopped reaching coordinators. Each call is fast (get 6 ms, ls 16 ms), but a read is one list plus one get per terminal, with a Mac server status check before every call, all inside one 250 ms deadline.

```diff
 snapshot (capacity, stalled check, coordinator, window, notice routing)
-  for each call: macOS server status probe
-  ls + one get per live terminal, all within 250 ms
+  one macOS server status probe per snapshot (1 s); a stopped core fails first
+  each ls/get: 500 ms, one 750 ms retry on timeout only
+  history scan capped at 2 s, live scan at 5 s
+  an incomplete read still fails closed
 stopped_addresses (stalled board)
-  its own 250 ms deadline
+  the same probe and per-call policy
```

## Evidence

- Fake Herdr at 10 ms per call, one Mac probe asserted per snapshot:

| Live terminals | snapshot | window_snapshot | coordinator_snapshot |
| --- | ---: | ---: | ---: |
| 25 | 302 ms | 345 ms | 345 ms |
| 50 | 579 ms | 624 ms | 623 ms |

  Every read found the coordinator, all builds and the last ticket; before, the same work exceeded the 250 ms deadline.
- Stress test at 240 ms per call: **before** `{'source': 'unreachable', 'reason': 'Herdr is unavailable'}` after 0.5 s; **after** `{'source': 'own', 'address': 't12'}`.
- Missing labels on the 50th terminal return an error, not a partial result; a stopped core still reads unavailable.
- Every caller of the three snapshot reads and `stopped_addresses` traced (capacity, stalled check, coordinator, window, wake and deferred notice routing, questions, pulls, remote actions).
- `scripts/gate.sh` exited 0.
- Not verified yet: the Mac CI run and a check on work_mac with its real terminals.

## Merge Danger

**Door:** two-way

**Blast Radius:** Herdr reads

When Herdr is truly hung, a read now takes up to a few seconds to fail instead of 250 ms.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
