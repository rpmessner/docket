## Summary

Tickets: docket-2up
Design: None: nothing a user sees changes.

The cross-project blocker read (`repository/blockers.rs` `read`) took the foreign repo's shared lock with `try_lock_shared` and refused at once. When a forked child still held a copy of a writer's lock descriptor, the read failed even after the writer had finished. It now waits up to 50 ms, using the same retry loop as the other lock sites:

```diff
 capacity.rs
+  retry_within(bound, attempt)          one loop for both modes
   lock_within(file, LOCK_WAIT)          exclusive, unchanged behaviour
+  lock_shared_within(file, READ_LOCK_WAIT = 50 ms)
 blockers::read
-  file.try_lock_shared()
+  lock_shared_within(&lock, READ_LOCK_WAIT)
```

A writer holding the lock past 50 ms still makes the read refuse, with the same error kind and message as before.

## Evidence

Probe: 1,000,000 shared reads per run against a writer that holds briefly, with and without a thread forking `true` in a loop. Three runs per arm.

| Arm | Before: spurious failures (no writer holding) | After: failures | After: longest wait |
| --- | --- | --- | --- |
| writer, no forks | 660 / 1234 / 837 | 0 | 20–25 ms |
| writer + forks | 31,945 / 28,888 / 30,366 | 0 | 15–20 ms |

Logs and probe source are in `builds/docket-2up/evidence/`.

Tests:
- `shared_wait_refuses_an_exclusive_lock_held_past_the_bound`.
- `shared_wait_takes_a_lock_released_during_the_wait`.
- `foreign_lock`: a writer holding the foreign common dir makes the edge refuse; an unlocked one resolves it.

The full gate is recorded with closeout at 3fd5df73.

## Merge Danger

**Door:** two-way

**Blast Radius:** lock waits

A foreign repo with a real writer now costs up to 50 ms per read before refusing; before, it refused at once. This is measured on Linux only; macOS flock was not probed. If heavier load stretches fork windows past 50 ms, spurious `unreadable repo` errors would return, and the bound would need raising.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
