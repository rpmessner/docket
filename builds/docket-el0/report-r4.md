# docket-el0 round 4: identify the Dock host window

The work_mac capture at `c07195a5` found the scratch Dock tile through Accessibility but produced no pictures. All four Dock-owned windows covered the display. The old size filter discarded all four.

Commit `ae18d2545c90f1b8773d2d557a60d3beb72d34ba` selects the single Dock-owned window at `CGWindowLevelForKey(.dockWindow)` that contains the Accessibility tile rectangle. It keeps the tile rectangle as ScreenCaptureKit's `sourceRect`, including when the host window fills the display. If the Dock tile is off-screen or unavailable, the helper asks the operator to make the Dock visible and stops without publishing pictures. The helper does not move the pointer or change Dock settings. The native badge implementation and launch hook are unchanged.

## Checks and review

- `python3 -B -m unittest discover -s scripts/mac` reported 35 tests: 34 passed and the Swift selection test was skipped on Linux. On macOS that test compiles the production helper and supplies four full-screen windows at the observed layers, plus a foreign owner, an off-screen tile, and a duplicate host. No local macOS SDK was available to compile or run it here.
- `git diff --check` passed. `docket check` returned `valid: true`.
- Standards: The Swift test exercises the same selector the capture uses. No product or guard changes.
- Spec: The filter matches by Dock PID, native layer, and tile containment instead of host size. It refuses an ambiguous host and leaves the pointer alone.
- Risk: Using a full-screen host does not request a full-screen image. ScreenCaptureKit still receives the bounded Accessibility tile rectangle. The actual crop remains unverified until work_mac runs it. Inspect every crop before publication.

The full command `timeout 6000 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-el0 --gate-timeout 5400 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` exited 0 in `t57t` at the pre-fix head `c6062d404a63cbb9dc753d4144d795275fab9cb5` against base `ebe4d3b20402744dcef79e12fafaed24ce04b3e9`. This round ran the requested Mac script unit suite at the fix instead of another full gate. No scratch window ran on Linux.

## Try it

On work_mac, make sure the Dock is showing. From a clean checkout at the new head, run `python3 -B -m unittest discover -s scripts/mac` to compile and exercise the Swift selector. Then run `python3 scripts/mac/capture-dock-badge.py`. Check the three before-and-after pairs for the Docket icon alone. The optional Command-Tab check still requires an operator. No browser preview or recording applies.
