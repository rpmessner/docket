## Summary

Tickets: docket-bc4
Design: None: nothing a user sees changes.

`docket doc show loop <ticket> --json` now returns the skills factory's `- Stage log: {json}` lines as typed entries, instead of under `unknown`:

```diff
 {
   ...loop fields,
+  "stage_log": [
+    { "at": "2026-12-18T…Z", "kind": "stage", "from": "prepare", "to": "build", "raw": "{…}" },
+    …in file order
+  ],
   "unknown": [ … ]
 }
```

`at` and `kind` are required. `from`, `to`, `graph`, `reason`, `evidence` and `foreman` are optional. `raw` keeps the line as written, so keys docket doesn't type yet are never lost.

A malformed stage-log line stays visible under `unknown` with its line number and does not fail the record. Coordinator routing (`herdr.rs`, `coordinator/notices.rs`) treats an unreadable loop as "no build", so failing the whole record on one bad line would silently drop that build from routing.

## Evidence

- Unit tests: entries come out typed and in file order across stage and event lines, and malformed lines are kept under `unknown` with their line number (`cargo test -p docket-core --lib loop_record`: 10 passed).
- CLI test: `doc show loop --json` returns `stage_log` and reports the bad line (`cargo test -p docket-cli --test documents loop`: 2 passed).
- The full gate is recorded with closeout at e2aaa482.

## Merge Danger

**Door:** two-way

**Blast Radius:** loop JSON

The JSON gains one key, `stage_log`, and no existing key changes. Stage-log lines that used to appear under `unknown` now appear there instead. Nothing reads `unknown` today.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
