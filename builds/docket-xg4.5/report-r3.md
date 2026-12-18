# Report: docket-xg4.5 (Build round r3 — Merge conflict resolution & recapture)

## What changed
Merged `origin/feat/docket-dnc.37.3-split-desk` (`c3af265c3f3115478a220ae0919232c088c568b7`, PRs #342–#349) into `feat/docket-xg4.5-scroll-cue` and resolved both merge conflicts while keeping both sides' behaviour intact:

- **`crates/docket-window/src/drawer.rs`:** Kept PR #346's (`docket-xg4.4`) unified `t.chrome` panel, top `reader_bar`, and `reader viewport` wrapper for both Ticket Reader and Document Drawer, wrapped its inner `content` with `scroll_cue::wrap(..., &self.scroll.drawer, t.chrome, t)`, and preserved the `document viewport` test target when `document` is true.
- **`crates/docket-window/src/list/view.rs`:** Kept PR #342's (`docket-xg4.9`) `Entry::Section` `.max_w(px(920.)).h(px(48.))` layout inside `scroll_cue::wrap_list(..., &self.list_scroll, t.background, t)`.
- Verified no new `overflow_y_scroll` / `track_scroll` containers were introduced between `20a275bb` and `c3af265c`.
- All Edge cue overlay behaviour (`crates/docket-window/src/scroll_cue.rs`, `Theme::is_light`, pane wirings across Tickets/Decisions/Readers/Messages/Remote, and unit + real-rendered input tests) remains intact from `report-r2.md`.

## Evidence
Captured: c3af265c3f3115478a220ae0919232c088c568b7 19b2ac484a8258ee89ebeae8c967dcfd6eba7586

- **Manifest:** `~/dev/utils/docket/builds/docket-xg4.5/evidence/manifest.json`
- **Captures (`Request::Shot` at 1x scale, made-up `acme`/`beacon` data, distinct Before at `c3af265c` and After at `19b2ac48`, all visually verified):**
  - `docket-xg4.5/1198-dark`: `1198-dark-before.png` (`1198×720`) → `1198-dark-after.png` (`1198×720`) (List with merged PR #342 status pills overflowing with Edge cue; Questions fitting with nothing extra)
  - `docket-xg4.5/1198-light`: `1198-light-before.png` (`1198×720`) → `1198-light-after.png` (`1198×720`)
  - `docket-xg4.5/658-dark`: `658-dark-before.png` (`658×720`) → `658-dark-after.png` (`658×720`) (Ticket Reader overflowing on `t.chrome` with Edge cue above sticky footer)
  - `docket-xg4.5/658-light`: `658-light-before.png` (`658×720`) → `658-light-after.png` (`658×720`)
- **Focused post-merge verification:** `cargo test -p docket-window --locked -- scroll_cue scroll_padding input_tests::list input_tests::reader_park` — 37/37 passed (including `list_rows_shots`, `list_sign_geometry`, `reader_and_document_scroll_clear_fixed_bottom_bars`, `reader_header_wraps`, and all 7 `scroll_cue` tests).

## Review findings (against `c3af265c3f3115478a220ae0919232c088c568b7`)
- **Standards:** Clean. Formatted with `cargo fmt --all`, zero `#[allow]`/`#[expect]`, zero float arithmetic, zero `unsafe`, crate boundaries preserved.
- **Spec (`docket-xg4.5`, `docket-q-40634b08588e6fcb`, `design-pack.md`, `visual-system.md`):** Clean. Document Drawer now uses `t.chrome` matching PR #346's unified reader surface so the Edge cue fade blends seamlessly; List retains PR #342's row/section layout and shows the Edge cue on overflow with nothing extra on fitting panes.
- **Risk:** Clean. Both conflict resolutions verified by real GPUI rendering (`Request::Shot`), input tests across both merged features (`list_sign`, `scroll_padding`, `reader_park`, `scroll_cue`), and the full workspace gate.

## Remaining work
None. Branch `feat/docket-xg4.5-scroll-cue` is cleanly merged with `c3af265c` and gated at `19b2ac48`; not pushed per standing rules.

## Commits (`feat/docket-xg4.5-scroll-cue`, since `c3af265c` merge-base)
- `1e53e14e` feat(window): add edge scroll cue overlay module (docket-xg4.5)
- `ac057f64` feat(window): apply edge scroll cue across scrolling panes (docket-xg4.5)
- `4175ac7e` test(window): add rendered scroll cue input and evidence tests (docket-xg4.5)
- `b01999d5` refactor(window): reuse scroll_pane helper for combined questions (docket-xg4.5)
- `4a8acb2e` Merge remote-tracking branch 'origin/feat/docket-dnc.37.3-split-desk' into feat/docket-xg4.5-scroll-cue
- `4c5a500f` test(window): capture scroll cue evidence frames at 1x scale (docket-xg4.5)
- `ec393aa5` Merge remote-tracking branch 'origin/feat/docket-dnc.37.3-split-desk' into feat/docket-xg4.5-scroll-cue
- `19b2ac48` Merge remote-tracking branch 'origin/feat/docket-dnc.37.3-split-desk' into feat/docket-xg4.5-scroll-cue

## Final gate
- **Passing HEAD:** `19b2ac484a8258ee89ebeae8c967dcfd6eba7586` (base `c3af265c3f3115478a220ae0919232c088c568b7`)
- **Command:** `flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock sh -c 'cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.5 --gate "nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh"'`
- **Recorded gate command:** `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`
- **Result:** `exit 0` (`check_gate docket-xg4.5: ok`, `gates feat/docket-xg4.5-scroll-cue: ok`)
- **Child terminals / scratch windows:** None started.
- **Browser checks / Try it:** None (`Browser checks: None` in brief; native GPUI window verified via `Request::Shot` captures and window input tests).
