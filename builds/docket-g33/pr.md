## Summary

Tickets: docket-g33
Design: None: nothing a user sees changes.

The full gate failed at random in `coordinator::parking`: `change` returned WouldBlock with no competing writer. `edit_config` took the config lock with `try_lock`, and flock is held per open file description, so a fork elsewhere in the same process briefly holds a copy of the lock descriptor until its exec. A `try_lock` in that window fails.

```diff
 capacity::edit_config
-  lock.try_lock()?                       fails during any concurrent fork-to-exec window
+  lock_within(&lock, 2s)?                retry try_lock every 5ms for up to 2s,
+                                         then WouldBlock as before (a real competing writer)
```

The bound keeps window handlers (parking a project calls this) from hanging on a stuck holder.

## Evidence

docket-core lib tests, `RUST_TEST_THREADS=8`, 200 runs under 12 CPU spinners: 17/200 failed before (all this WouldBlock), 0/200 after.

- `change_waits_for_a_briefly_held_config_lock`: holds the lock about 500ms; fails before, passes after.
- `change_refuses_a_config_lock_held_past_the_bound`: holds the lock through the call; `change` still returns WouldBlock after about 2s and succeeds once released.
- Mechanism probe (scratch crate, outside the repo): one thread `try_lock`s a lock file while another spawns `true` 3000 times; 106,630 WouldBlock out of 919,435 attempts with no other process.
- Full gate recorded with closeout at the head.

The same pattern in five other lock sites is filed as docket-ivw.

## Merge Danger

**Door:** two-way

**Blast Radius:** config edits

Setting the build limit or parking a project can now wait up to 2 seconds for another writer instead of failing at once.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
