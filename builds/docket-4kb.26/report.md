# docket-4kb.26 — divider design round

**Cursor only** was recommended and selected. Throwaway commits 6bd6bcd1e2ff1ff4ac7d60509a02242c3eadd54e and 2d8a43a184cd55e138d1de7f6cddb0ed5fe9cee1 on feat/docket-4kb.26-divider-round. Do not merge. In `crates/docket-window/src/divider.rs`, see `divider_ink` (no ink for cursor-only) and `divider_ring` (`.focus_visible` instead of `.focus`, keeping `track_focus` and `kit::ring`). Port only that behavior, not the test switches or snapshot override. `crates/docket-window/src/input_tests/divider/round.rs` exercises both options. No data, state transitions, drag handling or saved width changes.

## Views

Folder: `~/dev/utils/docket-dividerround/.pi/design/docket-4kb.26/`. Seven PNGs verified byte-for-byte against pr-assets. The offscreen renderer omits the cursor. GPUI reported `ResizeColumn` on hover and mid-drag for all three variants.

### divider-hover-1198
Before, cursor-only, hairline. Both options leave the gap empty, intentionally identical.

Image: https://github.com/rpmessner/docket/blob/b315ca6f8675c08284163d37dd79c6a5ca13c93a/docket-4kb.26/divider-hover-1198/today.png?raw=true
Image: https://github.com/rpmessner/docket/blob/b315ca6f8675c08284163d37dd79c6a5ca13c93a/docket-4kb.26/divider-hover-1198/cursor-only.png?raw=true
Image: https://github.com/rpmessner/docket/blob/b315ca6f8675c08284163d37dd79c6a5ca13c93a/docket-4kb.26/divider-hover-1198/hairline.png?raw=true

### divider-drag-1198
Before, cursor-only (no paint), hairline (1 px theme border while dragging only), unchanged F6 focus ring shared by both.

Image: https://github.com/rpmessner/docket/blob/b315ca6f8675c08284163d37dd79c6a5ca13c93a/docket-4kb.26/divider-drag-1198/today.png?raw=true
Image: https://github.com/rpmessner/docket/blob/b315ca6f8675c08284163d37dd79c6a5ca13c93a/docket-4kb.26/divider-drag-1198/cursor-only.png?raw=true
Image: https://github.com/rpmessner/docket/blob/b315ca6f8675c08284163d37dd79c6a5ca13c93a/docket-4kb.26/divider-drag-1198/hairline.png?raw=true
Image: https://github.com/rpmessner/docket/blob/b315ca6f8675c08284163d37dd79c6a5ca13c93a/docket-4kb.26/divider-drag-1198/keyboard.png?raw=true

## Verification and critique

Inspected all seven whole 1198×674 windows at full size. List and Your steps, 36 synthetic tickets across six epics, long titles and docket-dnc.37.17. No overlaps, cut glyphs, overflow or popovers; list ellipses and step wrapping are deliberate. RGB comparison to cursor-only: hover before differs only at x779, y58–617; drag hairline only at x716, y58–617 (560 pixels). Before and keyboard ring differences stay within x710–721, y56–619. No content shifts between options. Preserved the full 8 px hit area (Fitts's law), not just the 1 px line.

Hierarchy and color: the old bright bar competes with the active pane; both options remove it. The optional border has only 2.07:1 contrast against the well, so don't rely on it for feedback. Cursor and moving panels communicate resize; the keyboard ring remains prominent. Composition, typography, density and affordance: no further issues with this change. No brand file. No new text or async states.

All captures used Request::Shot with capture_motion. The snapshot creates a new window, so the fixture carries over the observed focus treatment and checks all eight gap pixels at y350 against the original headless frame, accounting for scale. 14 focused divider tests passed with DIVIDER_ROUND enabled, including blank gap after release, F6 ring and Left movement. Final recapture matched all seven files. Tab and standalone click were not separately exercised in this round.

## Review against 34672225a513a1627368135e02a238eb3e3cafe9

- Standards: fixed Clippy's test exclusion, method length, unused receiver and semicolons. No open findings.
- Spec: corrected the scale in the live-frame check. Both options and keyboard reference verified. No open design gaps.
- Risk: no public API, wire, concurrency, persistence or shared config changes. Test-only variants. No product deployment assessed.

Final `CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 scripts/gate.sh` exited 0 after lint fixes: `text guard ok (954 tests, 0 expectations)`; `Ran 10 tests ... OK`. Main checkout `docket check`: valid, no errors, 40 existing warnings. No scratch terminals or desktop windows. Remaining: separate product build for the selected option, including Tab and click regression checks.
