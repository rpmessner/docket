## Summary

Tickets: docket-lqi.28

Design: None: nothing a user sees changes.

On work_mac, the CLI's remote and stalled suites and one window test failed at random in ordinary parallel runs, on main and on every branch. Each test writes a fresh fake `hc` script, and macOS delays the first launch of a new script (140 ms alone, 2.6 s with 18 at once), which blew the snapshot read limits. Tests now run each fake once before any timed read.

```diff
 test helper: install fake hc
   write script atomically
+  run it once with --warm-up (exits before recording or replies), wait for success
 timed reads (coordinator, capacity, stalled, wake)
-  first call pays macOS's first-launch cost
+  every call hits a warm script
```

## Evidence

- Reproduced on Linux by making each fake sleep on its first launch only:
  **Before:** remote 11 failed, stalled 6 failed, `wake::stale_claim_go` failed with `listing: Kind(TimedOut)`.
  **After:** remote 27/27, stalled 18/18, window wake tests 3/3, with the same delay.
- The two cases work_mac saw fail even alone (`far_work::mark_remove_and_park`, `build_turns_agree_across_commands`) are the same cause and pass after.
- Test code only; no product timeouts changed. `scripts/gate.sh` exited 0.
- Not verified yet: three ordinary `scripts/mac/check.sh --full` runs on work_mac on this head.

## Merge Danger

**Door:** two-way

**Blast Radius:** tests

🤖 Generated with [Claude Code](https://claude.com/claude-code)
