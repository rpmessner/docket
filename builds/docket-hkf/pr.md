## Summary

Tickets: docket-hkf

Design: None: nothing a user sees changes.

Tests only. CLI tests that write a fake executable and then run it sometimes failed with `Text file busy` (ETXTBSY), failing publish gates for no reason in the change. The writer's handle could be inherited by a sibling test's fork; closing or renaming in the parent does not help while a child still holds it.

```diff
 write fake script
-  open for writing in the test thread, chmod, drop, exec
+  a short-lived child process writes the staged file and exits
+  parent waits, syncs through a read-only handle, sets the mode, renames into place
+  then exec
```

One shared helper (`tests/executable`) now serves every parallel Rust CLI script writer.

## Evidence

- Before: the remote test binary failed 2 of 50 runs (errno 26 at `coordinators.rs:34`, two different tests).
- After: 0 of 50, then 0 of 50 again on the final code (450 of 450 tests), with `RUST_TEST_THREADS=3`.
- A separate probe reproduced the mechanism: an inherited writer gives `Text file busy`; after that child exits, exec succeeds.
- `scripts/gate.sh` exited 0.

Nothing to try: tests only.

## Merge Danger

**Door:** two-way

**Blast Radius:** tests

🤖 Generated with [Claude Code](https://claude.com/claude-code)
