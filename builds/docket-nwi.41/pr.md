## Summary

Tickets: docket-nwi.41
Design: None: nothing a user sees changes.

`docket stalled --json` now says which slot job each waiting ticket is waiting for, so the dispatch scripts can tell a fix round from new work without ranking slots again.

```diff
 docket stalled --json
   board, tickets, skipped
+  slot_waits: [{"ticket": "...", "job": "fix_round"}]   # waiting jobs in this repo and scope; omitted when none
 human output, capacity ranking: unchanged
```

`job` uses the existing slot job values (`JobKind`).

## Evidence

- **Before:** `stalled_slot_waits` failed: `slot_waits` was `Null`, expected one `fix_round` row.
- **After:** 59 slot and 33 stalled tests pass. The regression checks the exact fix-round row, leaves out a granted ticket and a running build, and checks that `slot_waits` is omitted when nothing waits.
- A probe on the built CLI showed one wait-history read and no ranking lock.
- With nothing waiting, the unscoped JSON fixture is byte-for-byte unchanged.
- **Not verified:** the skills-side reader (its own change).

## Merge Danger

**Door:** two-way

**Blast Radius:** stalled-json

An added, optional field; existing readers ignore it.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
