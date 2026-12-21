## Summary

Tickets: docket-mac
Design: None: nothing a user sees changes.

The Mac's updater never reached the desktop: it piped its check-in into `hc exec` without `-i`, so the desktop's `docket updater check-in` read nothing, and it read `hc exec --json` streams as plain text when they're base64. The footer's check-in count stayed at 0 enrolled.

```diff
 updater on the enrolled Mac
-  hc exec --json HOST -- docket updater check-in --json   < payload
-  stdout/stderr taken as text
+  hc exec -i --json HOST -- docket updater check-in --json   < payload
+  scripts/updater_hc.py decodes the base64 stdout and stderr (both calls: check-in and receipt)
   bad receipt   → existing rejection path
-  bad check-in  → (crash path)
+  bad check-in  → logged; schedule status kept, desktop not marked offline
```

The test fakes now match `hc`'s real argument and stream format, and a live test runs the transport through the local `hc` (skips only when `hc` is absent).

## Evidence

- **Before:** with real `hc 0.1.23`, the check-in child got `EOF while parsing a value`. The live test failed on stdout (`''` instead of the made-up payload) and stderr (still base64).
- **After:** all five check-in tests pass, including the live one, and all 38 updater checks pass against the installed CLI. A smoke run through local `hc exec` with a scratch data folder got `accepted`, listed exactly one machine in `docket updater check-ins --json`, and read the scratch install receipt.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at 9c39e441 on base c22fcdb2.
- **Not verified:** the enrolled Mac's live poll and the real footer count. The unit tests on work_mac come next; the live poll changes that machine's updater state, so it's the owner's step after merge.

## Merge Danger

**Door:** two-way

**Blast Radius:** updater

Only the updater's two `hc exec` calls change. Receipts, identity checks and install history are unchanged, and an offline or rejected receipt still keeps the prior install.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
