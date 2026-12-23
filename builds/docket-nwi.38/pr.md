## Summary

Tickets: docket-nwi.38
Design: None: nothing a user sees changes.

**Protected files:** this changes `scripts/gate_slot.py` and `scripts/test_gate_slot.py`, both under the protected `scripts/` path. Approving merges them. `scripts/gate.sh` doesn't change.

Gates waiting for a machine gate slot now go in arrival order. Before, whichever waiter polled first after a slot opened took it, so on a busy machine a late gate could jump ahead and an early one could time out without running any checks.

```diff
 gate_slot.py (waiters sharing a lock folder)
-  every waiter polls; the first to see a free slot takes it
+  register in arrival order under a short mutex
+  only the queue head may take a slot (including a higher slot freed when load drops)
+  print the position on the first wait and whenever it changes
+  each waiter holds a private file lock; the OS releases it on exit, even SIGKILL,
+  so a dead waiter never strands the queue
```

Slot count, load threshold, arguments and exit codes are unchanged.

## Evidence

- **Before:** `test_waiters_run_in_arrival_order` failed with `third waiter took the free slot`.
- **After:**
  - All 12 gate-slot tests pass. They cover:
    - three waiters in order, and no repeated line at a stable position;
    - a killed waiter dropping out, and a killed slot holder freeing its slot;
    - the head taking a higher slot first.
  - The gate passed at the head.
- **Not verified:** macOS.

## Merge Danger

**Door:** two-way

**Blast Radius:** gates

Only updated checkouts join the queue; an older checkout's wrapper still respects the slot locks but can't be ordered. Dispatch's gate timeout still starts before the slot is taken, so a long queue can use up the time limit; that's a skills follow-up.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
