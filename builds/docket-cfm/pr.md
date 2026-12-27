## Summary

```diff
 gate_locks: who holds a gate lock whose recorded holder exited
   match each process's fds against the lock id from /proc/locks
-    by stat device:inode only
+    by stat device:inode, or the lock: lines in /proc/<pid>/fdinfo/<fd>
 tests
-  fixed sleeps, single tries, holder matched by command text, temp dir from TMPDIR
+  wait on conditions; holder matched by pid; inspect tests use /var/tmp when it exists
+  mermaid test deadline 60 s under cfg!(test) (2 s in the app)
```

Tickets: docket-cfm

The gate-lock test failed every publish today. The cause is a real bug: on btrfs, `stat` on a file returns the subvolume's anonymous device number (`0:34` here), while `/proc/locks` prints the superblock's (`00:20`). So when a gate lock was held by an orphan after its starter exited, docket never found the live holder and reported the exited pid with an empty command. Publishes ran with `TMPDIR=/var/tmp` (btrfs) from today, so the test's lock file landed there; under `/tmp` (tmpfs) the two numbers agree and the test passed. Now each fd also matches through its `fdinfo` `lock:` lines, which use the `/proc/locks` format. The `gate.sh` without flock holder check uses the same ids.

Two other tests that failed under load now wait on conditions: the slot-window fixture polls until ranked, as the window's next poll does, and the design-pack mermaid test redraws until the diagram shows.

## Evidence

- **Before:** `live_orphaned_holder_is_resolved_via_proc_fd` failed in every run with `TMPDIR=/var/tmp` (`holder: GateHolder { pid: <exited flock>, command: "", worktree: None }`) and passed with `TMPDIR=/tmp`. Under load, slots window failed 1/20 and mermaid 3/20.
- **After:** new unit tests `fdinfo_lock_lines_use_the_proc_locks_device_format` and `orphan_scan_finds_the_live_process_when_the_recorded_holder_is_gone`. The `docket-platform` test binary with `--features client` passed 20/20 runs under load with `TMPDIR=/var/tmp`; slots window and mermaid 0/100. `scripts/gate.sh` and the targeted test commands passed at the pinned head.

Nothing to try by hand: it shows only when a gate's lock holder exits early on btrfs.

`cargo test -p docket-platform --lib gate_locks` without `--features client` runs no tests; the gate list adds the `--features client` form.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

Gate-holder reporting only adds matches: a holder found before is still found, and a false match needs another fd locked on the same device and inode, which is the same file. One extra `fdinfo` read per fd, only when a waited lock's recorded holder is gone. On kernels without `fdinfo` lock lines, behaviour is as before.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
