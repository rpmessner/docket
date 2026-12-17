## Summary

Tickets: docket-x44

Design: None: the existing notice and Refresh keep their look; only when they appear changes.

The Pull requests tab froze until the hourly reset whenever GitHub answered with any rate-limit error, even with thousands of points left.

```diff
 on listing error
-  looks like a rate limit -> pause every checkout until the hourly reset
+  confirmed 0 GraphQL points, reset ahead -> timed notice until reset
+  other limit answer -> retry after Retry-After, else 60/120/240/480 s
+  success -> clear the pause (unless a newer throttle arrived)
 on Refresh
-  blocked by the pause
+  one real listing of the displayed checkout
 docket pull show URL (verified CLOSED or MERGED)
+  tells the running window; the card leaves at once, no GitHub call
```

## Try it

Pull requests tab: Refresh always lists. Merge a pull request and run `docket pull show URL`: its card leaves the window right away.

## Evidence

- **Before:** stubbed `gh` reproduced a wait until reset with 3,190 points left, no retry after a 30-second Retry-After, a blocked Refresh and a false rate-limit message.
- **After:** regression tests pass for those cases, a true zero-point wait, ordinary offline failures, repeated throttles, a late success not clearing a newer throttle, and a stale listing not restoring a withdrawn card.
- `scripts/gate.sh` passed at 71f04e5e after the reboot (window 672 passed).
- **Not verified:** a live GitHub throttle; which headers `gh` passes through.

## Merge Danger

**Door:** two-way

**Blast Radius:** pull-requests

The new `pull_finished` window message is best effort: an older or absent window just keeps its next listing. No stored records, approvals or CLI JSON change.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
