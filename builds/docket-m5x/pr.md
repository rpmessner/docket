## Summary

Tickets: docket-m5x
Design: None: nothing a user sees changes.

Docket stops depending on foreman's leftovers.

```diff
 registry
-  docket's projects files, else foreman's registry (with a "copy it" notice)
+  docket's projects.toml and projects.local.toml only; a missing registry names the file to create
 write lock (per checkout)
-  .docket-write-lock and .foreman-write-lock
+  .docket-write-lock
 note author
-  --actor, DOCKET_ACTOR, FOREMAN_ACTOR, user
+  --actor, DOCKET_ACTOR, user
```

## Evidence

- **Before:** three regression tests failed on the old code: the CLI printed the foreman copy notice; a write took the retired foreman lock; a note was signed by FOREMAN_ACTOR.
  **After:** all three pass. 49 focused tests pass (documents, write, foreign), including registry merging and lock contention between checkouts.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at fb4e077d on base 7eb28887.
- Nothing to try by hand on this machine: its registry is already docket's own.

## Merge Danger

**Door:** two-way

**Blast Radius:** machines

A machine still reading foreman's registry loses project routing after this lands. work_mac is one: merge only after docket-f2t (`docket registry adopt`) lands and the owner has run it there. A foreman writer still running no longer shares a lock with docket.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
