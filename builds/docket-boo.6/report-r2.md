# docket-boo.6: Home work table, round 2

Commit `e876b584`. The On deck lane was right about the epic ticket itself. The table was right about the work inside the epic, but showed that rollup without saying it was about the children. The table now uses the lane card's own state, reason, and queue place for **Epic ticket**, and keeps **Child work** separate.

**Departure from the approved picture:** Option A showed one line per epic. The “What’s happening” cell now uses two lines for epics that also appear in a lane: one for the epic ticket and one for child work. In the fixture these are Tide station rollout, Pier sensor checks, and Ferry status boards. Other epic rows and standalone rows keep their prior layout. The split lets an epic ticket say “On deck · Not in line yet” without hiding that its children are building or held.

**Blocked count:** The [expanded group](evidence/r2/five-held-proofs.png) lists five distinct tickets: two under Ferry, two under Tide, and Audit berth markers outside an epic. The east-pier sensor appears in both Pier’s and its parent Tide’s child rollup; the lane counts that ticket once. Neither epic ticket is counted as Blocked merely because a child is.

**Verification:** The rendered regression failed before the fix on the missing epic ticket status and now passes. It compares the same epic in both views and expands the Blocked group to check five distinct ticket IDs. All six Home input tests, `docket check`, and the full `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` passed.

**Try it:** Open Home (`docket ui send home`) and choose All projects. Compare an approved epic in On deck with its **Epic ticket** line below the lanes. Expand the Blocked group and compare the affected tickets with **Child work** and standalone rows.

[Five matched before/after pairs](evidence/r2/manifest.json) · [Revised epic rows](evidence/r2/epic-progress-after.png). Pairs use normal builds and the same fictional fixture in private Sway at 1600 × 1280 in the light theme.

Captured: 6307c4ec76767c617582ca5edbb43e78435b4364 e876b584c0e916b6949479c2b170bb2e13b01aa4
