## Summary
- The footer's epic coordinator button now reads "Focus epic coordinator" / "Start epic coordinator" wherever the epic title does not fit the row. The title is never clipped, so there is no ellipsis and no doubled space.
- Where even that does not fit, the existing stacked footer takes over and shows the full title.
- The tooltip carries `Focus <full title> coordinator · <summary>`. The accessible name stays the whole title.
- Only the label rule changed. The densities that already fit the title are untouched. The old shrink-with-ellipsis title button (`secondary_with_fitted_title`) is removed.

Captured: 2191c49974a0d1277c522e46c9466e48ee88a238 30a41ff94a6b0d2d1a54dab2eca4b40fbe6d78a1

## Evidence
- New render test `epic_button_says_epic_when_the_title_does_not_fit` runs Focus and Start with a long title at 600, 620, 640, 658, 660 and 1198 px. Every case is the word, the stacked footer, or the plain full-title button at 1198 px. It requires Focus to reach both epic and stacked, and Start to reach epic.
- New unit test `the_tooltip_holds_the_full_title_where_the_button_says_epic`.
- Existing footer tests pass unchanged (`footer_scope`, `board_lanes::initline`), including the accessible-name test.
- Pictures: `~/dev/utils/docket/builds/docket-xg4.51/evidence/` (manifest at `manifest.json`):
  - `focus-600-dark`: unchanged, stacked.
  - `focus-620-dark`: before "Focus S… coordinator"; after stacked with the full title.
  - `focus-658-light`: before "Focus Search… coordinator" (doubled spaces); after "Focus epic coordinator".
  - `start-620-dark`: now stacked with the full title. The mockup report listed this one as inline "Start epic coordinator".
  - `start-658-light`: before "Start Review n… coordinator"; after "Start epic coordinator".
- The pictures are tight footer crops from the repo's native headless GPUI renderer on the same made-up data, with before at cached `origin/main`. This is not a private headless Sway. I did not look at the pinned mockup pictures (the pinned URLs did not load for me), so "matches the picked mockup" rests on the written mockup report.
- Final gate: `gates fix/docket-xg4.51-epic-word: ok` (`scripts/gate.sh`, run via `closeout.py gate`). Recorded at HEAD `30a41ff9`: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`.

## Merge Danger
- UI-only change in `crates/docket-window/src/connection/initiative.rs`, plus tests. No persistence, wire format or public API.
- Any other test or automation that looks for the shrunk-title button now finds the word button. The button still registers under the whole-title name, so lookups by name keep working.

## Review notes
- Standards: no new abstractions; one tiny helper (`action_tooltip`) so the tooltip is testable; dead kit code removed; clippy clean with warnings denied.
- Spec: the label is the full title or "epic", the tooltip holds the title, and the stacked footer shows the full title. Only the label rule changed.
- Risk: layout is unchanged. The existing `ShortTitle` density now renders a fixed-width word button, and the row floor probe measures that same button, so stacked versus inline is decided from real widths.
- Unverified: the new render test was not run red against the base. I reasoned that it would fail, because the base never produces the word label. The pictures show the before and after differences.
- Not done: no browser or Sway session, per the brief ("Browser checks: None").
