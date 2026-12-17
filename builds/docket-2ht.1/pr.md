## Summary

Tickets: docket-2ht.1

Design: None: nothing a user sees changes.

First piece of the local updater (docket-2ht): the desktop records the last install it verified, so other machines have one trusted target to follow. It only advances after the installed CLI and the relaunched window both report the merged revision.

```diff
 desktop install (coordinator)
-  cargo install …; relaunch window
+  DOCKET_SOURCE_SHA=<merged sha> cargo install …   (CLI stamped with its source)
+  relaunch; docket ui state reports source_sha
+  docket install-receipt publish <sha>
+    refuses unless the CLI's stamp and the live window (PID-checked) both match
+    writes {version, generation+1, source_sha} under one lock, atomically
 docket install-receipt --json      reads it; no window or checkout needed; fails if missing or invalid
```

## Evidence

- **Before:** `install-receipt` was an unknown command. **After:** 9 CLI tests pass: closed window, old windows without the field, mismatched CLI, malformed and unknown records, first publish, 17 → 18, duplicates and rollback.
- In a scratch HOME, an installed stamped build refused to publish with its window closed and published generation 1 once a window reported the same revision.
- `scripts/gate.sh` exited 0.
- Not verified on macOS; the receipt path uses the same XDG data dir logic as the rest of docket.

## Merge Danger

**Door:** two-way

**Blast Radius:** install

🤖 Generated with [Claude Code](https://claude.com/claude-code)
