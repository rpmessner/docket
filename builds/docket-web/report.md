# docket-web — design round

**Recommendation: Wrap + roomy columns (`wrap`).** Every title and close-confirmation warning wraps cleanly inside its card with zero clipping or hidden words, the Active card's mono ID and hover Copy icon sit inline on the `6/7 done · 1 ready · 1 approved` metadata row instead of dropping to a separate right-aligned line, and raising the Graph epic-map column floor (`>=600` → 2 cols, `>=900` → 3 cols, `>=1200` → 4 cols) gives `1198` default split (`767 px`) two roomy `361 px` columns and `1198` narrow split (`536 px` min) one roomy `502 px` column. Mockups only — discard the throwaway prototype commit; do not merge it.

## Regression diagnosis (`ea50a805` / `41af53d4` vs `4b7b2769`)

- **Not a PR #358 (`docket-xg4.23`) regression.** Running the exact same synthetic `harbor` fixture (`Request::Shot`) at current tip `ea50a805` (Rust code identical to `41af53d4`; PR #359 touched only `README.md`) and at `4b7b2769` (before PR #358 shared styles and PR #350 scroll cue) produces **pixel-identical card geometry** at every tested width:
  - `658` single pane (`ticket_width = 644`, 2 cols): `tile-harb-1` `300×83`, `tile-harb-2` `300×142`, `tile-harb-3` `300×98` at both `4b7b2769` and `ea50a805`.
  - `1198` narrow 45% split (`ticket_width = 536` min split, 2 cols): `tile-harb-1` `246×106`, `tile-harb-2` `246×142`, `tile-harb-3` `246×98` at both `4b7b2769` and `ea50a805`.
  - `1198` default 65% split (`ticket_width = 767`, 3 cols): `tile-harb-1` `238×106`, `tile-harb-2` `238×142`, `tile-harb-3` `238×142` at both `4b7b2769` and `ea50a805`.
- **Which screen it is:** The **Graph epic map** (`Overview::tiles::<Diagram>` in `crates/docket-window/src/overview.rs` + `graph_tile` in `crates/docket-window/src/graph/map.rs`, plus `All projects → Graph` via `Overview::group_tiles`), and `Shell::finished_controls` in `crates/docket-window/src/backlog.rs` (shared with Board and Work approvals). Board's epic map (`Project::BOARD = true`) always uses 1 column, 4 state-count boxes, and icon-only hover copy; only Graph's epic map renders the multi-column card grid, `6/7 done / 1 ready / 1 approved` counts, and right-aligned `id [Copy number]` row.
- **Root-cause commits (all predating `4b7b2769`):**
  1. **`ca40ef97`** (`docket-b1a`, `crates/docket-window/src/backlog.rs:554-568`): `Shell::finished_controls` appends `"Close epic? Undo reopens without restoring approval."` as a bare `&str` child inside `div().flex().flex_wrap()`. Without a wrapping container (`div().w_full().min_w_0()`), GPUI/Taffy lays the text out at its ~285 px single-line width so it paints past the card's right border and cuts off mid-word (`"restoring a"` at `536 px`, `"restoring"` at `767 px`, right border overflow at `658 px`) at both `4b7b2769` and `ea50a805`.
  2. **`b984bec1`** (`crates/docket-window/src/overview.rs:542-551`): `Overview::tile` appends `crate::number::reveal(...)` (`Presentation::Inline`, `justify_end()`) as a separate `flex_col` child on `!board` tiles. That drops `id [Copy number]` onto its own right-aligned line below the Active card's counts, wastes ~20 px of invisible `opacity(0.)` height on every unhovered card, and places the ID row awkwardly between the title and `Close epic` on Finished cards.
  3. **`23b282f9`** (`crates/docket-window/src/overview.rs:94-104`): `columns(width, false)` uses `500..=749 => 2` and `750..=999 => 3`, producing cramped `228–246 px` cards at both the minimum split width (`536 px`) and default `1198` split (`767 px`).
  4. **`ac057f64`** (PR #350, `docket-xg4.5`, between `4b7b2769` and `41af53d4`): added `scroll_cue::wrap` (28 px bottom fade + 36×3 px centered horizontal handle pill) to `Overview::tiles` and `grouped_graph`, visible at the bottom of overflowing panes.
- **What did not reproduce on Linux headless GPUI:** Finished-title clipping by a card's own bottom border and a horizontal scrollbar / second-column cutoff at the pane's right edge did not reproduce on Linux at either `4b7b2769` or `ea50a805` (`Overview::tiles` uses `overflow_y_scroll()`, `grid_cols` uses `GridTemplateMinSize::Zero`, and cards have no fixed height or `overflow_hidden()`). At tight viewport heights, the bottom-most row of cards is faded by the viewport's bottom scroll cue.

## Design pack

Full pack saved at `~/dev/utils/docket/builds/docket-web/evidence/design-pack.md`.

- **Data:** Skipped — no table or column changes.
- **State:** Skipped — no state machine or event changes.
- **Flows:** Skipped — Data and State are both skipped.
- **UI:** Shared `docket-xg4.23` kit styles only (no new colours, fonts, or button kinds).

### Folder and option → change mapping

- **Local capture folder:** `~/dev/utils/docket-boardclip/.pi/design/docket-web/` (layout `<change>/<option>.png`)
- **Published `pr-assets` commit:** `ec526523e4f078267224ac2c9289dd7853a9c123` (all 15 local PNGs verified byte-for-byte against Git blobs)
- **Changes (5, alphabetical):** `graph-map-1198-narrow-dark` (1198 px, 45% min split `536 px`, dark), `graph-map-1198-split-dark` (1198 px, 65% default split `767 px`, dark), `graph-map-1198-split-light` (1198 px, 65% default split `767 px`, light), `graph-map-658-dark` (658 px single pane, dark), `graph-map-658-light` (658 px single pane, light).
- **Options:**
  - `today` → **Today** (all 5 changes). Close confirmation overflows past the card's right border at every width; Active card `id [Copy number]` drops to its own right-aligned line; unhovered cards reserve ~20 px blank height; Active counts omit `·` separators.
  - `wrap` → **Wrap + roomy columns (recommended)** (all 5 changes). Wraps close confirmation inside `div().w_full().min_w_0()` with paired `Confirm` + `Cancel` (`gap_2()`) below; puts `6/7 done · 1 ready · 1 approved` inline with mono 12 px ID (`t.ticket_id_cached`) and hover Copy icon (`kit::icon_button`); top-aligns Finished bracket count `({total})` to title line 1; wraps long Finished titles in full; raises column floor (`>=600` → 2 cols, `>=900` → 3 cols, `>=1200` → 4 cols).
  - `ellipsis` → **Single-line Finished titles + hover tooltip** (all 5 changes). Same wrapped close confirmation, `·` separators, and inline mono ID + hover Copy icon, while keeping today's denser column breakpoints (`>=500` → 2 cols, `>=750` → 3 cols) and truncating Finished titles to one line (`…`) with full title in the shared `connection::Tip` hover tooltip.

## Evidence

Fifteen whole-window `Request::Shot` PNGs, synthetic `harbor` repo (1 hovered Active epic at `6/7 done · 1 ready · 1 approved`, 2 open Finished epics with `harb-2` confirming close, 4 closed Finished epics with long titles). Ordered by option (`wrap`, then `ellipsis`), changes alphabetically, with `today` immediately before the option on first use of each change:

**Option 1: `wrap` (recommended) vs `today`**

Image: https://github.com/rpmessner/docket/blob/ec526523e4f078267224ac2c9289dd7853a9c123/docket-web/graph-map-1198-narrow-dark/today.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ec526523e4f078267224ac2c9289dd7853a9c123/docket-web/graph-map-1198-narrow-dark/wrap.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ec526523e4f078267224ac2c9289dd7853a9c123/docket-web/graph-map-1198-split-dark/today.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ec526523e4f078267224ac2c9289dd7853a9c123/docket-web/graph-map-1198-split-dark/wrap.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ec526523e4f078267224ac2c9289dd7853a9c123/docket-web/graph-map-1198-split-light/today.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ec526523e4f078267224ac2c9289dd7853a9c123/docket-web/graph-map-1198-split-light/wrap.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ec526523e4f078267224ac2c9289dd7853a9c123/docket-web/graph-map-658-dark/today.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ec526523e4f078267224ac2c9289dd7853a9c123/docket-web/graph-map-658-dark/wrap.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ec526523e4f078267224ac2c9289dd7853a9c123/docket-web/graph-map-658-light/today.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ec526523e4f078267224ac2c9289dd7853a9c123/docket-web/graph-map-658-light/wrap.png?raw=true

**Option 2: `ellipsis`**

Image: https://github.com/rpmessner/docket/blob/ec526523e4f078267224ac2c9289dd7853a9c123/docket-web/graph-map-1198-narrow-dark/ellipsis.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ec526523e4f078267224ac2c9289dd7853a9c123/docket-web/graph-map-1198-split-dark/ellipsis.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ec526523e4f078267224ac2c9289dd7853a9c123/docket-web/graph-map-1198-split-light/ellipsis.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ec526523e4f078267224ac2c9289dd7853a9c123/docket-web/graph-map-658-dark/ellipsis.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ec526523e4f078267224ac2c9289dd7853a9c123/docket-web/graph-map-658-light/ellipsis.png?raw=true

## Review notes

- **Standards:** Throwaway `#[cfg(test)]` mockup switch (`overview::MOCKUP_MODE` / `MOCKUP_HOVERED`) across 4 files plus `input_tests::board_clip`. Default mode `0` leaves existing production rendering untouched; `cargo check -p docket-window --locked`, `cargo fmt --all --check`, `git diff --check`, and focused `overview::tests`, `input_tests::finished`, and `input_tests::board_clip` all pass with zero warnings. Throwaway commit must be discarded, not merged.
- **Spec / UX (`ux-critique`):**
  - *Fixed in mockup:* Close-confirmation right-edge text escape (`major issue`, Composition); `Confirm`/`Cancel` split across opposite card edges (`minor issue`, Composition/Gestalt proximity); dropped right-aligned Active ID + `Copy number` row and 20 px dead height on unhovered cards (`major issue`, Information Density); vertically-centered Finished counts drifting on multi-line titles (`minor issue`, Visual Hierarchy); missing `·` separators between Active counts (`visual-system.md` decision 4).
  - *Open / trade-offs:* In `ellipsis`, long Finished titles truncate to ~28 chars on 238–246 px cards (hiding identifying words behind hover), Active card ID wraps to a second line below ~255 px, and stretching a 1-line Finished card next to a 144 px confirming card leaves blank interior space. In `wrap`, 658 px and 536 px narrow split show slightly fewer Finished cards above the fold than `ellipsis`. Brand consistency lens skipped (no `mood.md`, `voice.md`, or `tokens.md`).
  - *Not verified in this round:* macOS `.SystemUIFont` metrics on `work_mac` (only Linux headless GPUI with bundled `Geist` tested), keyboard Tab-focus reveal of the inline Copy icon in the real build (mockup drove icon visibility from `overview::hovered` so `Request::Shot` could picture it), and `All projects → Graph` (`grouped_graph`) combined with `docket-xg4.20` (Board section order / Finished compaction).
- **Risk:** Mockup-only branch; zero persistence, wire, or config changes.

## Remaining work

Once the owner picks `wrap` or `ellipsis`, implement the chosen option cleanly on a fresh branch from the integration tip:
- Fix `Shell::finished_controls` (`backlog.rs`) so confirmation text always wraps inside `div().w_full().min_w_0()` with `Confirm`/`Cancel` grouped below (covers Graph, Board, and Work approvals).
- Move Graph epic-map ID + hover/focus Copy icon inline into `graph_tile` (`graph/map.rs`, `overview.rs`) using `t.ticket_id_cached` + `number::beside_number` (or focus/hover-aware `CopyIcon`), with `" · "` count separators and `Theme::count_bracket` on Finished cards.
- Apply the picked column breakpoints (`wrap`) or single-line Finished title truncation with `connection::Tip` tooltip (`ellipsis`), add layout/clipping regression tests for narrow panes and `Close epic?` confirmation, and verify on `work_mac` to confirm macOS `.SystemUIFont` metrics also keep every card inside bounds.

## Verification and handoff

- **Throwaway commit SHA on `design/docket-web`:** `e798d893423e99c88cb63b255655911a943cd751`
- **Published `pr-assets` commit SHA:** `ec526523e4f078267224ac2c9289dd7853a9c123` (15/15 PNGs verified byte-for-byte against Git blobs)
- **Recorded gates via `closeout.py gate docket-web` at `e798d893423e99c88cb63b255655911a943cd751`** (under `flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock timeout 3600`; result: `check_gate docket-web: ok`, `gates design/docket-web: ok`):
  1. `git diff --check`
  2. `/usr/sbin/mise exec -- cargo fmt --all --check`
  3. `timeout 600 nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 /usr/sbin/mise exec -- cargo test -p docket-window --locked --lib overview::tests` (3 passed, 0 failed)
  4. `timeout 600 nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 /usr/sbin/mise exec -- cargo test -p docket-window --locked --lib input_tests::finished` (4 passed, 0 failed)
  5. `timeout 600 nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 /usr/sbin/mise exec -- cargo test -p docket-window --locked --lib input_tests::board_clip` (1 passed, 0 failed)
- **Scratch windows / child terminals:** None started; verified zero stray `docket` scratch windows or child terminals.
