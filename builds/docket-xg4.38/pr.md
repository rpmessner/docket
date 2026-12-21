## Summary

Tickets: docket-xg4.38
Design: docket-xg4.38 docket-q-0bc27effc585d2e9 a9258e32631bd98346e075174504a5279eeb74e0352af2acec49d0fb32262512 Change list
Visual change: docket-xg4.38/card-1198-dark: the pull request card offers View 10 changes instead of a 16-picture cutoff (1198 dark).
Visual change: docket-xg4.38/card-658-light: the same card at 658 light.
Visual change: docket-xg4.38/viewer-1198-dark: the change list opens with named Before and After pairs (1198 dark).
Visual change: docket-xg4.38/viewer-658-light: the end of the list at 658 light, with the last three changes whole.
Visual change: docket-xg4.38/partial-658-light: a failed After on change 9 with Retry beside it, and a loading After on change 10 (658 light).

A pull request with more than 8 pictured changes now publishes and reviews: View N changes opens a scrolling list of named pairs, and each opens full size.

```text
PR card -> View N changes
  list of named pairs (Before | After), Find change jumps to a row
  Open comparison -> both pictures full size
  Esc -> back to the same row, focus restored (Enter reopens it)
  failed side -> Retry beside it; the other side stays
body check
- refuse a 17th picture
+ refuse a body over 64 KiB UTF-8, before parsing, with a size error
  approved keys, matching capture refs and distinct pinned pictures still required
  Approve rechecks every side under the approval lock
```

Design questions keep their 16-picture limit. PRs without named pairs keep the single-picture viewer.

## Try it

Open **Pull requests** in Docket once a PR with more than 8 changes is published (docket-2tn's and docket-xg4.35's are waiting on this). Click **View N changes**, scroll to the last change and open its comparison; press Esc, then Enter: the same comparison reopens.

## Evidence

Captured: b6c30477891ab8c4b84c2d69c0cd3ee0dfb21034 6b17b910894e35f55ce2c56bfb7ed80e1676c7aa

Native captures of a made-up Relay PR with a fake forge in headless Sway, before at the integration tip and after at the merged head.

- **Before:** the 20-picture core test failed on the old count and prefix cutoffs; the integration CLI rejected docket-xg4.35's real 6,333-byte body at 16 pictures.
- **After:** that body passes `docket pull check-body` unchanged; deleting its tenth After names the missing side; padding past 64 KiB reports the size limit. 15 `design_review` tests pass, including 20 unrelated pictures placed before the pairs. The window test scrolls to change 10, reopens it with Enter after Esc, logs all 20 reads during the locked approval and writes no receipt when only the last After is corrupt.
- **Differs from the pictures:** the window keeps today's project chrome and narrow tabs. At 658 the range label can read "Showing 7–10" while the whole rows are 8–10, because row 7's bottom gutter is in view; filed as a follow-up.
- Gate exit 0 at 6b17b910 on base b6c30477 (`scripts/gate.sh` plus the verify-merge check and its unit tests).

## Merge Danger

**Door:** two-way

**Blast Radius:** PR review

Approval still rechecks every picture under the lock; per-picture byte and size limits are unchanged and no stored format changes.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
