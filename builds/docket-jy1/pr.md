## Summary

Tickets: docket-jy1

Design: Specified: the owner described the look

When GitHub's hourly allowance ran out, the Pull requests screen said "GitHub unavailable or offline" and kept polling. Now it names the limit, waits for the reset and resumes by itself.

```diff
 pull listing fails
-  any failure -> "GitHub unavailable or offline"; poll again every 60 s
+  primary rate limit -> one gh api rate_limit lookup for the reset
+    "GitHub rate limit reached. Pull requests refresh again at HH:MM." (local time)
+    every repo in the window pauses until then, then lists again on its own
+  secondary limit -> same pause with a bounded wait
+  network failure -> unchanged offline message
```

Visual change: docket-jy1/rate-limit-658: the stale line names the rate limit and the refresh time instead of "GitHub unavailable or offline", at 658 px
Visual change: docket-jy1/rate-limit-1198: the stale line names the rate limit and the refresh time instead of "GitHub unavailable or offline", at 1198 px

## Evidence

Captured: 22dd73b3c2dd8647cb9a6161a6405596c16b3b31 d8e95affb45f056a801f4a26ce2a34a78bfb99c2

- Made-up project, fake `gh`. **Before:** the rejection showed the offline message and kept retrying. **After:** calls were `pr list`, `api rate_limit`, then `pr list` at the exact reset second; three repos shared one reset lookup and made no calls in between.
- A fake DNS failure still renders the old offline notice, pixel for pixel.
- **Polling cost, measured:** 180 GraphQL points per hour per repo per open window (one listing a minute at 3 points). Three desktops' windows with several repos each approach the 5,000-point hourly limit on their own.
- `scripts/gate.sh` exited 0 (window 652 passed).

## Merge Danger

**Door:** two-way

**Blast Radius:** pull request reads

🤖 Generated with [Claude Code](https://claude.com/claude-code)
