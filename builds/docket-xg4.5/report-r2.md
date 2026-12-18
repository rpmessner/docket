# Report: docket-xg4.5 (Build round — Edge cue)

## What changed
Implemented the owner-approved **Edge cue** design (`docket-q-40634b08588e6fcb`, `63f46136a1df695f0ca98b49ea51dc45fa93b1055e0dee98d64ff971de77b477`) across all vertically scrolling panes in `docket-window`:

- **Core overlay module (`crates/docket-window/src/scroll_cue.rs`, `crates/docket-window/src/theme.rs`, `crates/docket-window/src/lib.rs`):**
  - Added `scroll_cue::wrap`, `scroll_cue::wrap_fitted`, and `scroll_cue::wrap_list` painting a non-interactive `canvas` overlay driven directly from GPUI's `ScrollHandle` / `UniformListScrollHandle` (`max_offset().y`, `offset().y`, viewport bounds) with zero float arithmetic and zero lint expectations.
  - When content fits (`max_offset.y == 0`), nothing extra is painted.
  - When content continues below (`scrolled_y < max_y`), paints a `28px` surface-matched bottom fade (`transparent` → pane background at `0xf0`), a `10px` subtle bottom inner shadow (`0x16` on light themes, `0x40` on dark themes via luminance-based `Theme::is_light`), and a centered `36×3px` rounded handle mark (`t.muted` at `0xaa`, `1.5px` radius, `7px` from bottom, clamped on narrow panes and omitted on tiny panes).
  - When scrolled down (`scrolled_y > 0`), paints a `14px` surface-matched top fade (`0xf0` → `transparent`).
- **Wired across every scrolling pane covered by `design-pack.md`:**
  - **Tickets:** Board epic map (`overview.rs`), Board lanes & All-projects board (`board.rs`), List (`list/view.rs`), Timeline & remote timeline (`timeline/view.rs`), Backlog (`backlog.rs`), Grouped graph (`graph/map.rs`).
  - **Decisions:** Questions single & all-projects (`view/panes.rs`), Pull requests & PR card (`view/panes.rs`), Your steps (`view/panes.rs`), Work approvals (`go/view/awaiting.rs`, `go/view.rs`), Answered list & full-question view (`answered.rs`), Evidence preview & step document (`view/panes.rs`, `evidence.rs`).
  - **Readers, Messages & Remote:** Ticket reader (`t.chrome`) & Document drawer (`t.surface`) (`drawer.rs`), Messages list & reader (`view/messages.rs`, `view/messages/reader.rs` using `wrap_fitted` to preserve compact sizing when a message is open), Remote overview/tickets/reader/board (`machines/view.rs`, `machines/view/tickets.rs`, `machines/view/tickets/board.rs`).
- **Tests (`crates/docket-window/src/scroll_cue.rs`, `crates/docket-window/src/input_tests/scroll_cue.rs`):**
  - Unit tests for `scroll_cue::edges` (fitting, top, mid-scroll, bottom, overscroll) and `scroll_cue::handle_rect` (centering, narrow clamping, tiny-pane omission).
  - Real-rendered GPUI window input tests (`Request::Shot` pixel verification + `PlatformInput::Scroll` + click-through) verifying:
    - Overflowing `List` paints the bottom handle while fitting `Questions` paints none (dark & light, `1198×720`).
    - Overflowing `Ticket Reader` paints the bottom handle, scrolls smoothly via real wheel events through the overlay, shows top fade mid-scroll, clears the bottom handle at the bottom, and opens overflowing `design.md` in the Document drawer on click (which also paints the bottom handle on `t.surface`) (dark & light, `658×720`).
    - Fitting `Board` overview paints no handle, while overflowing `Board` lanes, overflowing `Timeline`, and overflowing `Questions` paint the bottom handle (dark & light).
  - Updated `scroll_cue_evidence_frames` to render and assert 1x scale (`1198×720` and `658×720`) matching other builds.

## Evidence
Captured: 20a275bb2f500a0759ac8e7eacf4417d186e349e ec393aa586da05bab5adef5b8a2042f50c40aca6

- **Manifest:** `~/dev/utils/docket/builds/docket-xg4.5/evidence/manifest.json`
- **Captures (`Request::Shot` at 1x scale, made-up `acme`/`beacon` data, distinct Before at `20a275bb` and After at `ec393aa5`, all visually verified):**
  - `docket-xg4.5/1198-dark`: `1198-dark-before.png` (`1198×720`) → `1198-dark-after.png` (`1198×720`) (List overflowing with Edge cue; Questions fitting with nothing extra)
  - `docket-xg4.5/1198-light`: `1198-light-before.png` (`1198×720`) → `1198-light-after.png` (`1198×720`) (List overflowing with Edge cue; Questions fitting with nothing extra)
  - `docket-xg4.5/658-dark`: `658-dark-before.png` (`658×720`) → `658-dark-after.png` (`658×720`) (Ticket Reader overflowing on `t.chrome` with Edge cue above sticky footer)
  - `docket-xg4.5/658-light`: `658-light-before.png` (`658×720`) → `658-light-after.png` (`658×720`) (Ticket Reader overflowing on `t.chrome` with Edge cue above sticky footer)
- **TDD RED → GREEN:**
  - RED: `scroll_cue::tests` failed on `overflowing_pane_tracks_top_middle_and_bottom_scroll_positions` and `handle_mark_centers_near_bottom_and_clamps_small_panes`; `input_tests::scroll_cue::overflowing_reader_shows_bottom_handle_and_clears_at_bottom` failed with `overflowing reader (Dark) missing bottom edge handle`.
  - GREEN: all 7 `scroll_cue` tests, `scroll_padding` tests after merging `origin/feat/docket-dnc.37.3-split-desk`, 42 + 71 focused wrapped-pane tests, and full workspace `scripts/gate.sh` pass at `ec393aa5`.

## Review findings (against `20a275bb2f500a0759ac8e7eacf4417d186e349e`)
- **Standards:**
  - *Fixed (Minor):* `crates/docket-window/src/view/panes.rs` (`combined_body`) duplicated the `scroll_pane` wrapper boilerplate; deduplicated via `Self::scroll_pane` in `b01999d5`.
  - *Open:* None. Pure visual derivation (no state machine needed), zero `#[allow]`/`#[expect]`, zero float arithmetic, zero `unsafe`, crate dependency rules preserved.
- **Spec (`docket-xg4.5`, `docket-q-40634b08588e6fcb`, `design-pack.md`, `visual-system.md`):**
  - *Open:* None. Matches the owner's picked **Edge cue** pictures (no scrollbar, soft surface-matched edge fades, subtle bottom shadow, centered bottom handle mark, nothing extra when fitting) across every scrollable pane covered in the design round; preserves clickability and uses only existing theme tokens.
- **Risk:**
  - *Open:* None. No persistence, wire format, public API, shared config, or concurrency changes. Non-hitbox `canvas` overlay cannot intercept pointer or scroll events; proven by wheel scroll, click-through, `scroll_padding` compatibility, and layout tests across all wrapped panes plus the full workspace gate after merging `20a275bb`.

## Remaining work
None. Branch is merged cleanly with `origin/feat/docket-dnc.37.3-split-desk` (`20a275bb`) and gated at `ec393aa5`, ready for coordinator publication.

## Commits (`feat/docket-xg4.5-scroll-cue`)
- `1e53e14e` feat(window): add edge scroll cue overlay module (docket-xg4.5)
- `ac057f64` feat(window): apply edge scroll cue across scrolling panes (docket-xg4.5)
- `4175ac7e` test(window): add rendered scroll cue input and evidence tests (docket-xg4.5)
- `b01999d5` refactor(window): reuse scroll_pane helper for combined questions (docket-xg4.5)
- `4a8acb2e` Merge remote-tracking branch 'origin/feat/docket-dnc.37.3-split-desk' into feat/docket-xg4.5-scroll-cue
- `4c5a500f` test(window): capture scroll cue evidence frames at 1x scale (docket-xg4.5)
- `ec393aa5` Merge remote-tracking branch 'origin/feat/docket-dnc.37.3-split-desk' into feat/docket-xg4.5-scroll-cue

## Final gate
- **Passing HEAD:** `ec393aa586da05bab5adef5b8a2042f50c40aca6` (base `20a275bb2f500a0759ac8e7eacf4417d186e349e`)
- **Command:** `flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock sh -c 'cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.5 --gate "nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh"'`
- **Recorded gate command:** `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`
- **Result:** `exit 0` (`check_gate docket-xg4.5: ok`, `gates feat/docket-xg4.5-scroll-cue: ok`)
- **Child terminals / scratch windows:** None started; verified no scratch docket windows remain.
- **Browser checks / Try it:** None (`Browser checks: None` in brief; native GPUI window verified via `Request::Shot` captures and window input tests).
