## Summary

Tickets: docket-xg4.47
Design: None: nothing a user sees changes.

Restores three stalled-footer button checks from the closed pull request #479, as window tests. No product code changes.

```text
Stalled footer button
  Label fits at 1198 dark and 658 light.
  Button disappears when the live build read fails.
  An unreadable question leaves the count at 4, not 5.
```

## Evidence

- **Each test catches its regression.** In round 1, each one failed under a planted mutation, which was then reverted:
  - moving the button height put the label outside its bounds;
  - keeping a failed read's old state left the button visible;
  - counting the unreadable question produced `5 stalled`.
- **At the merge head:** `footer_scope` passes 4 tests and `stalled_display` 7. The merge head is a3d09dec, with main at 9da5efc5 merged in.
- **Gate:** `scripts/gate.sh` passes at a3d09dec.
- Nothing to try or capture: tests only.

## Merge Danger

**Door:** two-way

**Blast Radius:** tests

Only two window test files change.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
