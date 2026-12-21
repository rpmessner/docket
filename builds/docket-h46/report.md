# docket-h46 · Paired screenshot viewer

Design: docket-h46 docket-q-60af35e00a50f523 "A: stack when narrow" (owner pick; choice question, no proposal hash).

Built on `feat/docket-h46-paired-viewer`. `70caa53` implements comparison and parser tests, `539b3f3b130f09ee211d88b70226a17ebd1fb230` adds rendered tests. No push, PR, installation or ticket closure. The pre-existing untracked `tickets/docket-h46.md` is untouched.

Single remains the default and stays pane-local. Paired uses the full panes area in split view, with Before above After below 860 px and side by side otherwise. Arrow keys move by change, wrapping in both directions. A new row shows only After. Open either original; zoom and pan apply to both. A separate `window-screenshot-mode` file in the window journal remembers explicit choices across launches. Fallback does not save a choice.

PR grouping requires a two-column Before / After Markdown table. It preserves inline captions and the next caption row. No matching rows: Single with a reason. Mixed galleries keep unmatched images as individual stops. Raw HTML does not introduce fetches. Design changes with exactly two images are Before / After in declared order; other counts stay single. Switching options retains the mode and never chooses an answer.

## Try it

After coordinator installation, open Decisions → Pull requests → View N screenshots on a PR with paired rows. Choose Paired; resize between 658 and 1198, use ←/→, then Esc and reopen. Switch to Single to step one screenshot at a time. On a design question, open the slideshow and change options while paired. Try a PR without a table for the fallback.

Native GPUI, not a registered web app. No preview service, database, seed, walkthrough JSON or video. No scratch terminals or desktop windows opened. Headless tests used made-up stations, charts and alerts. `design.html` delivered to t1fx; all 13 local references resolved. The owner picked A. The law of proximity informed the placement of Before/After beside each original-image action. Composition check: top padding corrected in the mockups; no clipped controls in the final narrow/wide captures.

## Evidence

- 16 offscreen PNGs in `builds/docket-h46/evidence/` in the main checkout. `before/offscreen-fixture-{658,1198}-{pull,design}-single.png` is the original viewer with kln. Under `after/` the same names show Single; replace `single` with `paired` for comparison. Also `after/offscreen-fixture-{658,1198}-pull-{new,fallback}.png`. Captured at 2×. Compare wide Single with wide Paired for the pane change.
- Reproduce after captures from this worktree using an empty directory: `d=$(mktemp -d); DOCKET_PANE_SHOTS=$d DOCKET_DESIGN_SHOTS=$d CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 nice -n 19 mise exec -- cargo test -p docket-window --locked --lib paired`. Eight passed. The wider focused run (`--lib -- paired screenshots input_tests::design`) passed all 13.
- Red: parser returned no entries; rendered tests could not find Paired. Tests first passed with the original three PR tables. After the document-layout guard rejected `.md` test data, the coordinator approved `.txt` fixtures. Committed tables retain the real layouts with fictional URLs and captions only.
- Main-checkout `docket check`: valid, zero errors, 31 unrelated warnings. `git diff --check` clean.

## Review

Against `7e7fbd33e84bcff310ca1537250123953204649d`, separating integration changes from the 15 h46 files relative to `8dc1f5a`. Merged kln `6187a69` locally as `ce0fb74`, then integration including #179 as `030dfd5`; fetched and merged again before the gate (already up to date). No conflicts. kln overlaps: `viewer.rs`, `questions/design.rs`, `pulls/images.rs`, `input_tests/design.rs`. Kept its design option controls, image loading and approval logic. Nearby style/menu builds should check toolbar layout and pane overlay placement if they change these surfaces.

### Standards

Fixed: lint findings, test module placement, fixture paths and explicit machine effects. No protected changes in h46. No open findings.

### Spec

Important, fixed: the canvas mouse-down handler dismissed the viewer before the original-image click reached the button. A rendered test reproduced the missing recorded URL; the title now stops propagation and the test checks the exact target and open viewer. Stacked and full-width geometry, option switching, navigation, After-only, default and fallback tested. No open findings.

### Risk

Important, fixed: the first chart stub replaced the fixture used by the existing retry test. Isolated it to the new sessions; retry and partial-load tests now pass. Missing images cannot pair with a neighboring row: binding uses loaded URLs, tested with a missing half. Recreated a Shell against the same temporary journal and verified Paired; fallback preserves the setting. Existing approval and design tests passed. No wire or shared configuration change. Actual OS browser launches and live owner data were intentionally not exercised; the headless harness records open requests. No open Critical or Important findings.

## Final gate

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 nice -n 19 scripts/gate.sh` exited **0** at `539b3f3`. Full log `/tmp/docket-h46-gate.log`. 347 window tests passed. The gate log totals 627 Rust test passes including the boundary rerun, zero failed/ignored. CLI tests emitted missing-evidence and missing-recommendation messages; no compiler warnings blocked the gate.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (631 tests, 0 expectations)
Ran 10 tests in 0.260s
OK
```

Remaining: coordinator publication, owner review and installation. No build blocker.
