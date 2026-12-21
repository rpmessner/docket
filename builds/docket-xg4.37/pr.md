## Summary

Tickets: docket-xg4.37
Design: docket-xg4.37 docket-q-79f2ed208fd13593 fa58775376f52cbbc0d589b04c6b6479412b579fef2640b2617829725821dc16 Use the agreed labels and progress
Visual change: docket-xg4.37/epic-row: an epic row in List shows a progress meter and closed-of-total count, plus Blocked when every open child is blocked.
Visual change: docket-xg4.37/epic-reader: the epic reader shows the same meter, count and Blocked badge under Children.
Visual change: docket-xg4.37/machines-summary: Machines says "2 stuck" for two Stuck ledger entries.
Visual change: docket-xg4.37/far-summary: the far-ticket footer uses the same "2 stuck" count.
Visual change: docket-xg4.37/pr-mergeable: the All projects pull request cards say Mergeable, including the combined-card fallback.

```text
epic progress (List row and reader share one tally and one renderer)
  count   = closed children / all direct children   (ignores the List filter)
  Blocked = at least one open child, and every open child is blocked
  empty epic    → no meter
  complete epic → full meter, no Blocked
remote summaries (Machines, far ticket)
  "N stuck" from the existing Stuck ledger count
```

The Local footer, slot placement and far-ticket row labels are unchanged.

**Differs from the pictures:**
- The Local decision tab now says Needs you (from #451), and its pull request cards keep the newer layout; both already show Mergeable in before and after.
- An approved epic keeps its approval sign beside the ID, before the new meter, so its tooltip stays clear of the priority column. Neither pictured epic is approved, so the examples don't change; List tests check this at 548, 658 and 1198 px.

## Evidence

Made-up data, native window in headless Sway, 1198 × 900 dark and 658 × 900 light.

Captured: c22fcdb2ff331906118d90556d1d5f88254671a4 78aff463b823bb1d79586215f26a32a05940e27f

- **Before:** the status tests failed: no List count, no reader progress, no remote Stuck label. The first full run also caught the approval sign overlapping the priority column on approved epics (`input_tests::list_sign`).
- **After:** all 21 visual-system tests and all 5 list-sign tests pass; the sign geometry test now checks the meter sits between the ID or approval mark and the count.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at 78aff463 on base c22fcdb2.
- **Not verified:** live remote transport, screen readers and forced colors. At 658 px the All projects footer still clips the edge of "Builds: 8", as in the picked picture. The shared light red pill measures about 4.46:1, just under 4.5:1.

## Merge Danger

**Door:** two-way

**Blast Radius:** list-and-footers

Display only: no storage, wire or API change.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
