## Summary

Pull request observations no longer drop a row when their lock is briefly busy, and a recording failure is reported instead of silently dropped. This is also the `WouldBlock` lock flake that has failed several gates.

```diff
 record_in(dir, row)
-  lock = try_lock()            # WouldBlock at once if another handle holds it
+  lock = lock_within(LOCK_WAIT) # the shared two-second wait other writers use
   write row
 window pull refresh (background)
-  drop(observations::record(...))
+  on error: print repository and error to stderr
```

Row contents, filtering, de-duplication and writes are unchanged. The recorder still runs off the paint path.

Tickets: docket-p9m.19.8

## Evidence

- **Before:** `records_a_pin_when_a_busy_lock_is_released` failed with `WouldBlock` while a second handle held the lock, and a forced recording failure wrote nothing to stderr.
  **After:** the row lands once the lock is released, and stderr names the repository and the error.
- `pull::observations` passed 30 runs in a row at load 36 on 16 cores, with no failures.
- The existing pull refresh test still passes. The gate passed at `f689e519`.

Nothing to try by hand: this shows only as fewer gate failures and complete collision scores.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

A held lock can delay the background pull refresh by up to two seconds; it does not block drawing the window. Not run on macOS.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
