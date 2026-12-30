## Summary

In a narrow window, Home now shows tickets in the first screen: empty lanes shrink to one line, and On deck lists approved tickets even while Herdr is down.

```diff
 <Home narrow>
-  <Lane Building>       empty box: heading, 0, explanation on its own line
-  <Lane Finishing up>   empty box
+  <Lane Building>       one line: heading · 0 · "Nothing building."   (when empty)
+  <Lane Finishing up>   one line: heading · 0 · "No reviews, tests or merges."
   <Lane On deck>
-    Herdr down → "Working out the order…"
+    Herdr down → approved tickets in project order, no place numbers,
+                 "Approved tickets by project. Start order waits for Herdr."
+    Herdr up   → normal numbered order (unchanged)
```

A lane with tickets keeps its normal layout. Wide windows are unchanged. Follow-up to the gap the owner accepted in docket-boo.16 (docket-q-1af519bf3cbc9691).

Tickets: docket-boo.17
Design: docket-boo.17 docket-q-4e1a546a8f89ff80 11160c3b9ddeec46a1db71fdc5dc4a74b5897927a1663a7cbe7361d50f419378 B: two short lanes
Visual change: docket-boo.17/outage: narrow Home with Herdr and the forge down shows approved tickets in the first screen
Visual change: docket-boo.17/healthy: narrow Home with services up keeps the numbered order under one-line empty lanes
Visual change: docket-boo.17/wide: full-width Home, unchanged

## Try it

Make the window narrow (or open the review desk) with Herdr stopped. On All projects Home, Building and Finishing up each take one line when empty, and On deck lists approved tickets by project with no numbers. Start Herdr again: the numbers come back in the same window.

## Evidence

Eight made-up projects in a private Sway session, normal release builds on both sides, 1276 × 692 for outage and healthy, 1600 × 1000 for wide.

Captured: c72a6777afddbd01ef5d70e2817fb93f30c1bd00 38fd80b1e8b4f411f6cd613beb90dabf40f80492

| Change | Before | After |
| --- | --- | --- |
| docket-boo.17/outage | ![before](https://github.com/rpmessner/docket/blob/e064d8ee20c0b79065e95ca2259d3f9c9502f30a/docket-boo.17/outage/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/e064d8ee20c0b79065e95ca2259d3f9c9502f30a/docket-boo.17/outage/build-after.png?raw=true) |
| docket-boo.17/healthy | ![before](https://github.com/rpmessner/docket/blob/e064d8ee20c0b79065e95ca2259d3f9c9502f30a/docket-boo.17/healthy/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/e064d8ee20c0b79065e95ca2259d3f9c9502f30a/docket-boo.17/healthy/build-after.png?raw=true) |
| docket-boo.17/wide | ![before](https://github.com/rpmessner/docket/blob/e064d8ee20c0b79065e95ca2259d3f9c9502f30a/docket-boo.17/wide/build-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/e064d8ee20c0b79065e95ca2259d3f9c9502f30a/docket-boo.17/wide/build-after.png?raw=true) |

The wide pair and the folded warning strip in the outage pair are pixel-identical before and after.

Other states, after: Blocked rows visible with On deck empty ![blocked](https://github.com/rpmessner/docket/blob/e064d8ee20c0b79065e95ca2259d3f9c9502f30a/docket-boo.17/extras/build-blocked.png?raw=true) · a populated Building ![building](https://github.com/rpmessner/docket/blob/e064d8ee20c0b79065e95ca2259d3f9c9502f30a/docket-boo.17/extras/build-building.png?raw=true) and Finishing up ![finishing](https://github.com/rpmessner/docket/blob/e064d8ee20c0b79065e95ca2259d3f9c9502f30a/docket-boo.17/extras/build-finishing.png?raw=true) keep their layout · On deck in the first screen ![deck first](https://github.com/rpmessner/docket/blob/e064d8ee20c0b79065e95ca2259d3f9c9502f30a/docket-boo.17/extras/build-deck-first.png?raw=true), at the fold ![deck fold](https://github.com/rpmessner/docket/blob/e064d8ee20c0b79065e95ca2259d3f9c9502f30a/docket-boo.17/extras/build-deck-fold.png?raw=true) and expanded to all eight approved tickets ![deck full](https://github.com/rpmessner/docket/blob/e064d8ee20c0b79065e95ca2259d3f9c9502f30a/docket-boo.17/extras/build-deck-full.png?raw=true) · cold start in the outage ![cold](https://github.com/rpmessner/docket/blob/e064d8ee20c0b79065e95ca2259d3f9c9502f30a/docket-boo.17/extras/build-cold-outage.png?raw=true) · stale data ![stale outage](https://github.com/rpmessner/docket/blob/e064d8ee20c0b79065e95ca2259d3f9c9502f30a/docket-boo.17/extras/build-stale-outage.png?raw=true) ![stale herdr](https://github.com/rpmessner/docket/blob/e064d8ee20c0b79065e95ca2259d3f9c9502f30a/docket-boo.17/extras/build-stale-herdr.png?raw=true) · Herdr only ![herdr only](https://github.com/rpmessner/docket/blob/e064d8ee20c0b79065e95ca2259d3f9c9502f30a/docket-boo.17/extras/build-herdr-only.png?raw=true) and forge only ![forge only](https://github.com/rpmessner/docket/blob/e064d8ee20c0b79065e95ca2259d3f9c9502f30a/docket-boo.17/extras/build-forge-only.png?raw=true) · recovered ![recovered](https://github.com/rpmessner/docket/blob/e064d8ee20c0b79065e95ca2259d3f9c9502f30a/docket-boo.17/extras/build-recovered.png?raw=true) and again in the same window ![recovered again](https://github.com/rpmessner/docket/blob/e064d8ee20c0b79065e95ca2259d3f9c9502f30a/docket-boo.17/extras/build-recovered-again.png?raw=true) · the folded warning's Details ![details](https://github.com/rpmessner/docket/blob/e064d8ee20c0b79065e95ca2259d3f9c9502f30a/docket-boo.17/extras/build-warning-details.png?raw=true) and a failed Try again ![failed retry](https://github.com/rpmessner/docket/blob/e064d8ee20c0b79065e95ca2259d3f9c9502f30a/docket-boo.17/extras/build-warning-failed-retry.png?raw=true).

- The full deck shows all eight approved tickets and no blocked or unapproved ones.
- After merging #682, #685 and #686: a Building card with the new status line beside a one-line empty Finishing up ![building](https://github.com/rpmessner/docket/blob/e064d8ee20c0b79065e95ca2259d3f9c9502f30a/docket-boo.17/extras/build-building.png?raw=true). `cargo test --workspace --locked --no-fail-fast` at the final head: 2,804 passed, 7 failed. The seven are `docket-cli` `slots::window` tests that fail the same way on clean main c72a6777, while a real foreman is connected (docket-b0g, being fixed separately).
- `scripts/gate.sh` on Rust 1.101.0 stops at Clippy with the same eight findings as clean main c72a6777 (fixed separately by docket-cc1). The later steps passed separately: no-desktop build, `cargo deny`, lint floor, text guard, Python suites (one Mac test skipped), `docket check`.

## Merge Danger

**Door:** two-way. Layout of Home's lanes and On deck's offline list; no records change.

**Blast Radius:** small. Home's lanes in narrow windows and On deck while Herdr is down.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
