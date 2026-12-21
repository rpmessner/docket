## Summary

Tickets: docket-xg4.37.1
Design: docket-xg4.37.1 docket-q-5b216376968ba4f5 554488b921eac425f796e24182cfca82f8949148f208b0d646e6d37544d1ffe3 Separate Slot wait lane
Visual change: docket-xg4.37.1/board-slot: the Board gets a Slot wait lane between Ready and Building for approved tickets waiting only for a build slot; they leave Blocked, keep their Ready ring and approval mark, and read "Waiting for a slot" (wide) or "Slot wait" (narrow). The lane hides when empty and under Blocked only.

```diff
 Board lanes
   Blocked
   Ready
+  Slot wait        confirmed capacity waits (was: in Blocked)
   Building
   Stalled
 unset build limit: still "Builds: set limit" in Blocked
 List, epic map summaries, dispatch queue: unchanged
```

Also fixed on the way: the window checked Board targets by pairing Board cells with the List's four columns, so a fifth lane shifted Building out of place (4 Graph stage tests caught it). Board cells now pair with their own lane headers.

**Differs from the pictures:** the current app also shows the coordinator chip, `1 stalled` and a lower decision count with this fixture; filter controls are wider; the lane row sits 1 px lower. Card widths match. At 658 px the epic title truncates, and the epic-focused footer's **Focus** button is covered by the stalled chip at both revisions (an existing problem, not from this lane; tracked with the narrow footer in docket-xg4.42).

## Evidence

Made-up data (a fictional Atlas repo), native window in headless Sway at 1198 dark and 658 light; every frame checked the running window's source SHA.

Captured: 40833877aa09603d4933ec455ff2bb578aa23583 171e6d3772fee76078ddec50212d276bcd0c5c55

- Blocked drops from three cards to two, Slot wait gets one, and the owner-held card stays in Blocked.
- **Before:** `input_tests::wake::pickup_rows` failed with `missing Slot wait (1)`, the waiting card in Blocked. **After:** it passes with lane order, counts, placement, filters and the unset limit at both widths, along with the four `graph_stages` tests and 12 `graph::dashboard` tests.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at 171e6d37 on base 40833877.
- **Not verified:** live Herdr, screen readers, forced colours.

## Merge Danger

**Door:** two-way

**Blast Radius:** board

A fifth Board lane; narrow Boards wrap titles a little more, as pictured.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
