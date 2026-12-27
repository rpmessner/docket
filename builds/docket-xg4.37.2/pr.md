## Summary

Tickets: docket-xg4.37.2
Design: docket-xg4.37.2 docket-q-cea58b282b44cec4 3d2310c984db44a32e3c630fc25633e07b7899607a2735ec5dea19b15918d44d Count Stalled tickets
Visual change: docket-xg4.37.2/local-footer: the Local footer chip counts the selected project's Stalled Board tickets ("1 stalled" with pause bars) instead of the Work approvals Stuck ledger; hidden at zero or when Herdr's build state is unknown; the tooltip points to Tickets → Board → Stalled.

```diff
 Local footer chip
-  counts the Work approvals Stuck ledger
+  counts tickets the Board shows as Stalled in the selected project
+  hidden at 0, or when Herdr build state is unknown
 a claimed ticket with an unreadable hold or question: Board shows it Blocked, so it isn't counted
 Machines and far-ticket "stuck" chips: unchanged
```

**Differs from the pictures:** the approved picture had no coordinator controls. In the real window, No coordinator and Start coordinator also sit in the footer, and with the 12 px wider chip the Builds button is cut 12 px sooner. In the light sweep its right border goes below 705 px instead of 693 px. At 658 px it shows only "Builds", where before it showed "Builds: 1" without its chevron. That clipping already existed before this change, and docket-xg4.42 now tracks it; this PR doesn't change the coordinator or Builds layout.

## Evidence

Made-up data (a fictional Atlas repo), native window in headless Sway at 1198 dark and 658 light.

Captured: 40833877aa09603d4933ec455ff2bb578aa23583 10ff5699ff93833904b2e521577d47ee586f14ce

- The 74 × 26 px chip crop differs from the approved picture by zero pixels at both widths. Contrast is 6.12:1 dark and 4.55:1 light.
- **Before:** `local_footer_counts_stalled_tickets_not_the_work_approvals_ledger` and `footer_excludes_the_boards_unreadable_claims` failed. **After:** 12 rendered footer tests pass, covering zero and unknown counts, the tooltip, both unreadable cases, the ledger and the remote footer.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at 10ff5699 on base 40833877.
- **Not verified:** screen readers and forced colours.

## Merge Danger

**Door:** two-way

**Blast Radius:** footer

One footer chip's count and label; narrow footers clip a little sooner until docket-xg4.42.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
