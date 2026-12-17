## Summary

Tickets: docket-lqi.30

Design: None: nothing a user sees changes.

Two window tests failed on work_mac's full Mac check: `issue_chat` every run, `global_controls` once under load. Both are test fixture problems, not product bugs; the installed app is unaffected.

```diff
 issue_chat fixture (isolated PATH = fixtures + /usr/bin)
-  fake launcher and fake hc call bare `cat` (macOS keeps it in /bin, so it's missing)
-    -> root compares as "" -> exit 2 -> "Chat didn't start. Install or update coordinator-start…"
+  both call /bin/cat; the test shadows bare `cat` with exit 127 so a regression shows on Linux too
 global_controls fixture
-  pinned recorder reads Herdr with a 500/750 ms budget; Focus re-reads before launching
+  pinned recorders use the scan deadline, so a slow read under load no longer drops the focus call
```

## Evidence

- **Before (Linux, Mac conditions injected):** with bare `cat` removed and Herdr reads slowed to 850 ms, both tests failed (exit 101), reproducing work_mac's exact symptoms: the install/update message, and the two start lines without the pinned focus line.
- **After:** both pass under the same conditions, and in three concurrent runs on one CPU with a symlinked temp dir (6/6).
- No product launch code or production timeout changed. `scripts/gate.sh` exited 0 (window 652 passed).
- Not verified yet: the Mac. work_mac runs `issue_chat` alone, then three ordinary `scripts/mac/check.sh --full` runs at this head.

## Merge Danger

**Door:** two-way

**Blast Radius:** tests

🤖 Generated with [Claude Code](https://claude.com/claude-code)
