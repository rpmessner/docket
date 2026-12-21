## Summary

Tickets: docket-c9s.1
Design: None: nothing a user sees changes.

When a research report is sent back for more work, the stalled and Go lists now say so, and the sent-back report stops showing as unreported.

```diff
 stalled --json / ready --go --json row
+  send_back: { question, reviewed }   # only when the latest review sent it back
 stalled: unreported
-  current report.md                   # even after a reviewed send-back
+  hidden while an answered review names it; the next unnamed report round shows again
```

## Evidence

- **Before:** `research_send_back_accounts_for_the_reviewed_report` failed: the stalled row had no `send_back`.
  **After:** all 24 stalled tests pass. The regression drives the real CLI on a scratch repo, in JSON and text: the key is absent before a send-back, `report.md` is hidden after one, and a new report round shows again.
- A second failure found during the fix (a note before the report made `reviewed` name the note) is pinned too.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at 49f77295 on base 7eb28887.
- Nothing to try by hand: it shows only after a research report is sent back.

## Merge Danger

**Door:** two-way

**Blast Radius:** CLI

The new key is left out rather than written as null, so existing readers see the same rows. Pickup reasons, stale claims, the stalled count and the window are unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
