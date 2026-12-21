## Summary

Tickets: docket-6fl
Design: None: nothing a user sees changes.

An idle window stops polling back to back. Poll intervals and what the window shows are unchanged.

```diff
 remote snapshot whose reply can't be confirmed
-  treated as a lost machine -> retried on the next 1 s discovery tick
+  dropped -> retried at the existing 10 s interval (real disconnects still reconnect at once)
 checkout briefly unreadable
-  pull listing thrown away -> gh pr list again and again
+  listing hidden, kept; restored on its original 60 s schedule
 file events
-  wait-history.lock closing -> full model reload
-  loop.md / build document edit -> full model reload
+  watched by name; loop and document edits go to a small stage/drawer/evidence reader
 slot ranking every 3 s
-  rereads the whole wait history; reopens each repo to validate its questions
+  reads only new history bytes; reuses the repo it just validated (700 -> 300 ticket reads)
```

## Evidence

Private headless Sway, 3 synthetic repos with 100 tickets each, an 8.4 MB wait history, fake `gh` and `hc`; unoptimized builds; 65 s per sample.

| | Background CPU, before → after | Reads, before → after | Remote snapshots/min | `gh pr list`/min per repo |
| --- | ---: | ---: | ---: | ---: |
| Idle | 28.2% → 5.0% | 10.6 → 2.7 MB/s | 60 → 5.5 | 0.92 → 0.92 |
| Builds changing files | 75.7% → 19.6% | 27.2 → 8.6 MB/s | 60 → 5.5 | 0.92 → 0.92 |

- Of the idle 2.7 MB/s, 2.5 MB/s is the fake `hc` starting up; docket and Git read about 0.18 MB/s.
- A briefly unreadable checkout sent 4 `gh pr list` calls in 17 s before, and 0 after.
- Regression tests went red then green for each cause: the instant remote retry, the lost pull cache, the unrelated lock wake, loop edits waking the full model, and repeated question validation.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at 8a5c0d10 on base 40833877.
- **Not verified:** an installed release build and native macOS. A coordinator's self-build inferred from a loop edit can now show up to 3 s later, on the existing live poll. The remaining idle cost is the 3 s slot ranking (about 2.8 points of the 5%), filed as docket-nwi.30.

## Merge Danger

**Door:** two-way

**Blast Radius:** window-refresh

Which file events refresh what. A missed trigger would show stale data until the next poll.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
