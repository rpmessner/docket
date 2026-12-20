## Summary

Tickets: docket-11u
Design: None: nothing a user sees changes.

A docket write killed partway no longer leaves the project locked for good.

```diff
 with_write_lock
-  create_dir .docket-write-lock, .foreman-write-lock
-  ... remove both only on normal return        # panic or kill leaks them
+  publish each lock with its owner record (pid + process start time)
+    staged privately, then a no-replace rename
+  guards release both on success, error and panic
+  lock exists?
+    owner provably gone (dead, or pid reused)  -> recover it, then write
+    owner alive, or record unreadable          -> refuse; never break it
+    error names the lock, owner pid and age, and how to check before clearing
```

Lock order and the foreman lock name are unchanged. A second recovery can't move a successor's fresh lock (advisory lock plus inode check), and an old docket that still uses plain `mkdir` still contends on both names.

## Evidence

- **Before:** on 9d4c274f, `next_cli_write_recovers_after_killed_writer` killed a writer holding the lock; the next `docket stage` exited 2 with `.docket-write-lock: File exists (os error 17)`. After a panic, the next write failed the same way.
  **After:** 29 CLI write and read tests pass, including the SIGKILL, panic, live-holder and legacy-lock cases; 3 platform tests pass for a reused pid, an unreadable owner and a stale handle.
- macOS: the platform code passes Clippy for `aarch64-apple-darwin` on Linux; the runtime check (APFS locking and exclusive rename) runs on work_mac before merge.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at f5a4a1f0 on base 9d4c274f.

## Merge Danger

**Door:** two-way

**Blast Radius:** every docket write

Every write goes through this lock. Recovery needs a readable owner record and a confirmed dead or replaced process, so a live writer's lock is never taken.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
