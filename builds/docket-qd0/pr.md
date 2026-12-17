## Summary

Tickets: docket-qd0

Design: None: nothing a user sees changes.

`docket pull show URL --json` gains `approved_at`: the time of the owner approval that matches the live open head, or `null` whenever the existing check refuses. Version 1 and the five existing keys keep their meanings.

```diff
 {"version":1,"pull":"…","head":"…","approved":true,"reason":null,
+ "approved_at":"2026-12-17T00:00:00.123Z"}      // RFC 3339 UTC, Z; null when not approved at this head
```

For the skills merge queue (sk-3bm), which orders approved pull requests by approval time and today reads docket's private receipt to get it. Help, `--skill` and the pull approval contract say the same.

## Evidence

- Before: three CLI cases failed on the missing key (approved at the exact head, stale head, unreviewed). After: they pass; a later approval on another head never wins over the live head's; `01:00:00.123+01:00` is written as `00:00:00.123Z`.
- `scripts/gate.sh` exited 0.

## Merge Danger

**Door:** two-way

**Blast Radius:** every merge, until the guard update

**Do not merge before dotfiles dot-td7 is live.** The merge-approval guard (`merge-approval.py`, `require_approval`) requires exactly the five keys today, so a sixth key would refuse every merge. dot-td7 makes it accept `approved_at` as RFC 3339 or null and still refuse other keys.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
