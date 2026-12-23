## Summary

Tickets: docket-nwi.44
Design: None: nothing a user sees changes.

A ticket waiting for a date (a measurement week, a scheduled check) can be held until that date without being reported stale every hour. Until now the only timed hold was `condition:harness --reset-at`, which mislabels the wait.

```diff
 docket hold ID --waits-on
   <ticket> | condition:<name> [--reset-at …]
+  until:<UTC RFC 3339>     # same recheck path as --reset-at
+    before the deadline: held, not stale or stalled
+    at the deadline:     clearable (stays until docket release ID)
+    refused: malformed, non-UTC, at or before now, or combined with --recheck/--reset-at
 docket stalled --json
+  stale_holds[].waits_on   # optional, date holds only
```

`hold --list --json` uses existing fields: `waits_on`, `recheck.reset_at` and `clearable`. `ready --go` uses the existing "held by coordinator" wording, with the date.

## Evidence

- **Before:** `date_hold_is_listed_and_accounts_for_the_ticket_before_its_deadline` failed with `expected a valid wait target`, and the core deadline test found no `stale_holds[].waits_on`.
- **After:** both pass.
  - The CLI `pickup` and `stalled` tests pass (42), and so do the core `go`, `pickup` and `slot_holds` tests (40).
  - A controlled clock checks one nanosecond before the deadline and exactly at it.
  - Removing the future-date check, or the record consistency check, makes its test fail.
- **Real CLI, disposable repo:** a hold three seconds out wasn't stale before the deadline. After it, it was listed as clearable, dispatch's go-state board kept the row, and release removed it. The gate passed at the head.

## Merge Danger

**Door:** two-way

**Blast Radius:** holds

Older docket doesn't know `until:` and marks such a hold unreadable rather than clearing it early. Install the new docket before using a date hold. Other hold kinds are unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
