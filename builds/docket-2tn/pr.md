## Summary

Tickets: docket-2tn
Design: docket-2tn docket-q-940d47107e91a3bd 99263fc67e88563be16b053b6ffcbbe50d38180e1341b226e70359131e69d657 Counted
Visual change: docket-2tn/waiting-658-dark: with one question and one review waiting, the project badge and Decisions total read 2; Needs you stays 1 (658 dark).
Visual change: docket-2tn/waiting-658-light: the same at 658 light.
Visual change: docket-2tn/waiting-1198-dark: the split window's project badge reads 2 (1198 dark).
Visual change: docket-2tn/waiting-1198-light: the same at 1198 light.
Visual change: docket-2tn/focused-1198-dark: with Decisions hidden, the project badge and the badge beside Show decisions read 2 (1198 dark).
Visual change: docket-2tn/focused-1198-light: the same at 1198 light.
Visual change: docket-2tn/accepted-658-dark: after Accept, both totals return to 1, Results loses its badge and the Accepted receipt stays (658 dark).
Visual change: docket-2tn/accepted-658-light: the same at 658 light.
Visual change: docket-2tn/accepted-1198-dark: after Accept in the split window (1198 dark).
Visual change: docket-2tn/accepted-1198-light: the same at 1198 light.

A results review waiting for you now counts in the project badge and the Decisions total, so the numbers match what's actually waiting.

```diff
 project badge, Decisions total
-  questions + steps + pull requests + Go approvals
+  questions + steps + pull requests + Go approvals + results reviews waiting
 Needs you ledger badge
   unchanged (reviews live under Results, not the ledger)
 click the project badge
+  only a review waits -> open Results
   otherwise -> same destination priority as today
```

## Try it

From `~/dev/utils/counted`: `python3 .pi/counted-capture.py after .pi/counted-after-target/debug/docket /tmp/counted-try --only 658 dark` seeds a throwaway Harbour checkout and clicks Accept in a headless window. Compare `/tmp/counted-try/waiting-658-dark/after.png` with `accepted-658-dark/after.png`: Harbour and Decisions go from 2 to 1, Needs you stays 1, Results loses its badge.

## Evidence

Captured: b6c30477891ab8c4b84c2d69c0cd3ee0dfb21034 afc482715dae4e73e9a75f3fb81095529acb2525

Native captures of a made-up Harbour project in headless Sway, before at the integration tip and after at the merged head, all ten approved states.

- **Before:** both aggregate badges read 1 with a question and a review waiting; clicking the project badge with only a review waiting sent you away from Results; on the current tip the ledger badge wrongly read 2 too.
- **After:** all 12 Results window tests pass (both widths, both palettes, Accept, the hidden-pane total, the question-first destination).
- **Differs from the pictures:** the current tip groups local questions under Needs you, so the strip shows Needs you and Results rather than the older separate tabs; Pairing and the footer look different from the older mockups on both sides. The badges, receipt and Accept match the approved size, placement and colours.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at afc48271 on base b6c30477.

## Merge Danger

**Door:** two-way

**Blast Radius:** badge counts

Counts only: no record, wire or settings change.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
