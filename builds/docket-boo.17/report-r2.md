# Narrow Home build

Captured: a363939e707d7530ed7be5bd960c0ed073130363 772eca76713cc70b3b5535a1e83c0a278a1dd86e

Option B is in `08540fd4`. In narrow Home, empty Building and Finishing up each take one line. When Herdr is down, On deck lists approved tickets in project order without place numbers. The normal start order returns when Herdr answers.

**What to try:** Open [the outage pair](evidence/manifest.json) at 1276 × 692. In [the after picture](evidence/outage-after.png), “Mark accessible routes” is the first of four tickets visible without scrolling. [With Herdr answering](evidence/healthy-after.png), it shows `#1`. The 1600 × 1000 wide pair and the folded warning strip in the outage pair are pixel-identical before and after.

**Checked in private Sway:** [Blocked has visible rows with On deck empty](evidence/extra/blocked.png). A populated [Building](evidence/extra/building.png) or [Finishing up](evidence/extra/finishing.png) keeps its normal layout. The expanded deck showed all eight approved tickets and no blocked or unapproved tickets. In one window I checked cold start, stale data, recovery of each reader on its own, and the return of the numbered order. [Details](evidence/extra/warning-details.png) still opens and closes; Try again issued new reads, kept the warning during failure, and cleared it on recovery. No scratch window remains.

**Gate:** Formatting passed. Rust 1.101 Clippy stopped at the same eight lint locations as pristine `a363939e` (docket-cc1). I ran the later gate steps separately: the no-desktop build, 2,802 workspace tests, cargo-deny, lint floor, text guard, and Python suites passed (one Mac test skipped). `docket check` found no errors and reported existing tracker warnings. Nothing was pushed.
