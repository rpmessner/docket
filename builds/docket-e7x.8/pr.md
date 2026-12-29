## Summary

Tickets: docket-e7x.8
Design: None: nothing a user sees changes.

When a hand install holds the install lock while the Mac updater wakes, the updater waits and tries again on its next run, instead of crashing with a `BlockingIOError` traceback.

```diff
 Updater.run
-  with locked_install(): ...            # BlockingIOError escapes run()
+  acquire locked_install()
+    busy -> failure "waiting for the install lock"; return Retry
+            keep a staged (Ready) build for the next poll; no build started
   errors after acquiring the lock: existing failure and rollback paths
 scheduled poll
+  busy lock -> schedule-status.json "waiting for the install lock"; no failed check-in
 lock scope, installer, check-in format: unchanged
```

Stacked on docket-e7x.4's pull request: merge that first. `scripts/` is protected.

## Evidence

- **Before:** `ScheduleRollout.test_launch_agent_retries_when_hand_install_holds_the_lock` exited 1 with `BlockingIOError` from `mac/install.py:install_lock`; another process held the lock. The Linux metadata-lock and ready-build tests hit the same escaped exception.
- **After:** all three regression tests pass. The scratch Mac job exits 0, records the wait and sends no failure. The worker doesn't build during contention and reaches `Current` after release. A fresh poll reuses the staged build after release, without rebuilding.
  - Updater suite: 51 tests pass. Script tests: 91 pass.
- **Mac, at 6f86e6b9** (the Mac checks session; isolated checkout, scratch HOME and RUSTUP_HOME): both lock tests pass, and the CLI builds without warnings. The live LaunchAgent, enrollment and installed CLI were unchanged.

## Merge Danger

**Door:** two-way

**Blast Radius:** mac-updater

Only lock acquisition is caught; anything after it fails as before.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
