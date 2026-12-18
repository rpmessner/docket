# Report: docket-xg4.5 (Design round — mockups only)

## What changed
- Built a throwaway scroll-cue mockup prototype and offscreen capture harness on branch `design/docket-xg4.5` (`d6ad015c`) to compare scroll overflow indicators on overflowing vs fitting panes in dark and light themes at widths `1198` and `658`.
- Wrote `~/dev/utils/docket/builds/docket-xg4.5/design-pack.md` covering skip tests (`Data`, `State`, `Flows`), full scrollable-pane scope, `ui-patterns` states, and `ux-critique` findings on the rendered captures.
- Captured 16 whole-window `Request::Shot` PNGs with made-up `acme`/`beacon` repo data in `~/dev/utils/docket-scrollcue/.pi/design/docket-xg4.5/`.
- Published images via coordinator (`pr-assets` commit `be5c9f466ad193719c776455a34564de48e90762`, question `docket-q-40634b08588e6fcb`). No product code kept from this round; no `Try it` preview.

## Options and recommendation

### Option → change mapping
- **Local capture folder:** `~/dev/utils/docket-scrollcue/.pi/design/docket-xg4.5/`
- **Changes (4 views per option):**
  - `1198-dark`, `1198-light` — Split view: `List` (17 tickets, overflows vertically with row 10 clipped at the bottom edge) on the left + `Questions` (1 short waiting question, fits comfortably — verifies nothing extra renders when content fits) on the right.
  - `658-dark`, `658-light` — Narrow view: `Ticket Reader` on `acme-1.3` (`Documents` list overflows above the sticky action footer with `loop.md` clipped to ~2px of ascenders and `report.md`, `notes.md`, and the markdown body hidden below, matching Neon critique F7 screen 10).
- **Options (4 files per change):**
  - `current` (local `today`) — Baseline today: hard clip with no scrollbar or fade.
  - `scrollbar` (Option A) — Persistent proportional 6px rounded scrollbar thumb (`3px` radius, `3px` right inset, `4px` vertical inset, `28px` min height, `t.muted` at 60% opacity) when `max_offset.y > 0`; no fade.
  - `scrollbar-fade` (Option B — **Recommended**) — Same proportional 6px scrollbar thumb + surface-matched `24px` bottom fade (`transparent` → pane background) while content remains below and `14px` top fade when scrolled down (Neon critique F7's recommendation).
  - `edge-cue` (Option C) — No persistent scrollbar; `28px` bottom edge fade + subtle bottom inner shadow + centered `36×3px` indicator pill while content remains below.

### Recommendation
**Option B (`scrollbar-fade`)** is recommended, with **Option A (`scrollbar`)** as the clean fallback if you prefer crisp, un-faded bottom edges:
- In `scrollbar-fade`, the proportional thumb shows scrollability, content length, and position even when the viewport clip lands in whitespace, while the surface-matched bottom fade dissolves the ragged 2px clipped ascenders of row 10 (`1198`) and `loop.md` (`658`) into a calm continuation cue.
- Both `scrollbar` and `scrollbar-fade` render zero chrome on the fitting `Questions` pane, align cleanly with `Clear filters` in `List`, and avoid colliding with right-aligned `Age / Changed` text in both dark and light themes.
- `edge-cue` preserves right-edge pixels, but the centered horizontal bar reads like a mobile sheet drag handle and omits content-length/position feedback.

## Evidence (pinned `pr-assets` URLs)
Image: https://github.com/rpmessner/docket/blob/be5c9f466ad193719c776455a34564de48e90762/docket-xg4.5/1198-dark/current.png?raw=true
Image: https://github.com/rpmessner/docket/blob/be5c9f466ad193719c776455a34564de48e90762/docket-xg4.5/1198-dark/scrollbar.png?raw=true
Image: https://github.com/rpmessner/docket/blob/be5c9f466ad193719c776455a34564de48e90762/docket-xg4.5/1198-dark/scrollbar-fade.png?raw=true
Image: https://github.com/rpmessner/docket/blob/be5c9f466ad193719c776455a34564de48e90762/docket-xg4.5/1198-dark/edge-cue.png?raw=true
Image: https://github.com/rpmessner/docket/blob/be5c9f466ad193719c776455a34564de48e90762/docket-xg4.5/1198-light/current.png?raw=true
Image: https://github.com/rpmessner/docket/blob/be5c9f466ad193719c776455a34564de48e90762/docket-xg4.5/1198-light/scrollbar.png?raw=true
Image: https://github.com/rpmessner/docket/blob/be5c9f466ad193719c776455a34564de48e90762/docket-xg4.5/1198-light/scrollbar-fade.png?raw=true
Image: https://github.com/rpmessner/docket/blob/be5c9f466ad193719c776455a34564de48e90762/docket-xg4.5/1198-light/edge-cue.png?raw=true
Image: https://github.com/rpmessner/docket/blob/be5c9f466ad193719c776455a34564de48e90762/docket-xg4.5/658-dark/current.png?raw=true
Image: https://github.com/rpmessner/docket/blob/be5c9f466ad193719c776455a34564de48e90762/docket-xg4.5/658-dark/scrollbar.png?raw=true
Image: https://github.com/rpmessner/docket/blob/be5c9f466ad193719c776455a34564de48e90762/docket-xg4.5/658-dark/scrollbar-fade.png?raw=true
Image: https://github.com/rpmessner/docket/blob/be5c9f466ad193719c776455a34564de48e90762/docket-xg4.5/658-dark/edge-cue.png?raw=true
Image: https://github.com/rpmessner/docket/blob/be5c9f466ad193719c776455a34564de48e90762/docket-xg4.5/658-light/current.png?raw=true
Image: https://github.com/rpmessner/docket/blob/be5c9f466ad193719c776455a34564de48e90762/docket-xg4.5/658-light/scrollbar.png?raw=true
Image: https://github.com/rpmessner/docket/blob/be5c9f466ad193719c776455a34564de48e90762/docket-xg4.5/658-light/scrollbar-fade.png?raw=true
Image: https://github.com/rpmessner/docket/blob/be5c9f466ad193719c776455a34564de48e90762/docket-xg4.5/658-light/edge-cue.png?raw=true

## Review notes (diff `399c833989b6ebd297c1913593ae1a082d5ae515..d6ad015c`)
- **Standards:** Clean. Fixed initial `clippy::arithmetic_side_effects` (switched to `u32` saturating pixel math matching `graph/paint.rs`), `clippy::too_many_lines` / `clippy::type_complexity` (extracted `TaskSpec` and helpers), `clippy::disallowed_methods` (`fs::write` → `docket_platform::save_capture`), and `let_underscore_must_use` (`drop(...)`). Zero warnings, zero `#[allow]`/`#[expect]`.
- **Spec (`docket-xg4.5`, `docket-xg4`, Neon F7):** Clean. Captures `today` plus 3 distinct options across 658/1198 and dark/light (16 PNGs total), proves overflowing vs fitting behaviour, includes `design-pack.md`. No ticket status modified.
- **Risk:** None for this throwaway branch; no persistence, wire format, public API, shared config, or concurrency changes. `Mode::current()` defaults to a no-op when `DOCKET_MOCKUP_OPTION` is unset.

## Remaining work
- Owner selects an option on `docket-q-40634b08588e6fcb`.
- Implementation round: wire the chosen cue across all scrollable panes listed in `design-pack.md` (Board, List, Timeline, Backlog, Questions, Pull requests, Steps, Approvals, Answered, Ticket Reader, Document Drawer, Messages, Remote views), add `16px` bottom scroll padding so the last item clears any bottom fade when scrolled to the end, and add focused automated tests asserting cue presence on overflow and absence when fitting.

## Commit & gates
- **Branch / HEAD:** `design/docket-xg4.5` @ `d6ad015c`
- **Scratch windows / child terminals:** None started.
- **Recorded gates (`closeout.py gate docket-xg4.5`):**
  1. `/usr/sbin/mise exec -- cargo fmt --all --check`
  2. `CARGO_BUILD_JOBS=4 nice -n 19 /usr/sbin/mise exec -- cargo clippy -p docket-window --all-targets --locked -- -D warnings`
  3. `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 nice -n 19 /usr/sbin/mise exec -- cargo test -p docket-window --locked shot::tests`
  - Result: `check_gate docket-xg4.5: ok`, `gates design/docket-xg4.5: ok` at `d6ad015c`.
