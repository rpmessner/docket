## Summary

Tickets: docket-nwi.31
Design: None: nothing a user sees changes.

Tests can no longer send notices to a real Herdr terminal. On 2026-12-20 a test run sent two batches of seven "[docket] Slot granted: app-1 ..." notices to the live global coordinator.

```diff
 slot read (crates/docket-cli/src/slots.rs)
   save grant
-  Machine::notify -> live coordinator snapshot -> global route -> hc send
+  notifier passed in at the reader boundary (required)
+    production: same route, wording, after the history append, outside the lock
+    tests: a recorder or a no-op
 test builds (Rust harnesses and the CLI binary they run)
+  can't resolve the live hc: must pin a recorder or declare a scratch fixture root
+  inherited Herdr socket/session variables are stripped
+  a notice with no recorder panics before looking up a recipient
```

The cause: six slot transaction tests in docket-nwi.30's working tree shared an `app-1` fixture; they faked the snapshot for ranking, but the notifier fetched a separate live snapshot, whose global route covered the scratch repo.

## Evidence

- **Before:** replaying those six tests against a recording `hc` reproduced exactly seven `app-1` sends; the new guard regression recorded one send and didn't fail.
- **After:** the same six tests with the injected notifier sent nothing; the guard regression panics before reaching `hc`; 55 slot tests, 2 CLI read tests (with the Python contracts) and 2 Herdr isolation tests pass with zero new calls to the real `hc`. The existing grant test still records exactly one notice across reads.
- Gate (`scripts/gate.sh` with a scratch `XDG_RUNTIME_DIR`, Herdr variables unset, no real `hc` on PATH) exit 0 at 7bfe5b4e, merged with integration 5ee53984; 333b2cb8 touched none of these paths.
- **Not verified:** native macOS; the optional live `hc exec` contract took its existing skip.

## Merge Danger

**Door:** two-way

**Blast Radius:** tests

Every slot reader caller now passes a notifier; any branch adding slot tests (docket-nwi.30, #488) must pass a recorder or no-op after this merges.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
