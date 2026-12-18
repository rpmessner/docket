# docket-xg4.9 — design round

**Recommendation: Meta pill + 920px cap (`meta-pill-capped`).** It reclaims the most title width (~163 px) by removing the left status dot, middle status column, and per-row approval check; shows status once with both colour and explicit text via the existing `t.pill(color)` kit component (colour-blind safe, and handles `Backlog` / `Waiting on you` without special cases); aligns every title on a clean vertical left edge; and caps full-width rows at `920 px` with subtle hairline dividers so the eye never crosses a 500 px blank gap. Filed for owner pick as `docket-q-520f4db55b4544ea`. Mockups only — discard the throwaway prototype; do not merge it.

## Design pack

### Data
Skipped: no table or column changes.

### State
Skipped: no state machine or event changes.

### Flows
Skipped: Data and State are both skipped.

### UI
Source: `crates/docket-window/src/list/view.rs` and `crates/docket-window/src/list.rs` at `399c8339`. Synthetic `beacon` repo with 9 open tickets (2 epics, 7 tasks; `Building`, `Ready`, `Blocked`; approved direct, approved via epic, and 1 unapproved task; realistic 55–76 char titles). Empty states ("This repo has no tickets yet.", "No open tickets. Include Done to see closed tickets.", "No tickets match these filters."), search, filters, sorting, and row click/context menu behaviour are unchanged.

**Header note for the build round:** In `list_heading` (`crates/docket-window/src/list/view.rs:355-366`), `✓ Approved` is currently a static legend (`List Approved`) rather than an active filter in `Filters`. The option mockups hid it because the per-row `✓` column was removed; per coordinator note, the real build will keep the List header's `Approved` item as today.

Folder: `~/dev/utils/docket-listrows/.pi/design/docket-xg4.9/`. Local paths are `<option>/<change>.png`; published paths on `pr-assets` (`ac038582e000d37992aeb2a91cfde66c2bf42d84`) are `docket-xg4.9/<change>/<option>.png`.

- `current` → **Before** (all four changes). Status appears twice (left mark + 72 px word), per-row `✓` reserves 27 px on every row, `dates` reserves 128 px with ~35 px unused right padding, and full-width rows have no visual guide across ~500 px of empty space.
- `meta-pill-capped` → **Meta pill + 920px cap (recommended)** (all four changes). Drops left dot, middle status word, and per-row `✓`; places `t.pill(color)` at the start of line 2 beside `<id> · <epic>`; tightens right-aligned dates to 98 px; caps row width at `920 px` with `1 px` hairline dividers (`t.border` at 45% opacity); row height `48 px`.
- `left-mark-ruled` → **Left mark + full-width rules** (all four changes). Keeps only the left `state_mark` (dot/spinner) and drops the middle status word and per-row `✓` (non-column states `Backlog` / `Waiting on you` append to line 2); tightens right-aligned dates to 98 px; adds full-width `1 px` hairline dividers; keeps `44 px` row height. Quietest visual density, but relies on dot colour/spinner alone for `Ready` vs `Blocked`.
- `right-pill-banded` → **Right pill column + alternating bands** (all four changes). Drops left dot and per-row `✓`; replaces the middle status word with a compact `72 px` right-hand `t.pill(color)` column for vertical tabular scanning; tightens right-aligned dates to 98 px; uses alternating `t.surface` row bands across full width instead of divider lines; keeps `44 px` row height.

## Evidence

Sixteen whole-window `Request::Shot` captures, synthetic data (`beacon`). Each group is `current`, `meta-pill-capped`, `left-mark-ruled`, `right-pill-banded`. Verified all 16 local PNGs match the Git blobs at `ac038582e000d37992aeb2a91cfde66c2bf42d84`.

**1198-dark-split** — Split view, dark theme. `current` truncates the 3 longest titles; all three options show all 9 titles in full with status once and no per-row check.

Image: https://github.com/rpmessner/docket/blob/ac038582e000d37992aeb2a91cfde66c2bf42d84/docket-xg4.9/1198-dark-split/current.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ac038582e000d37992aeb2a91cfde66c2bf42d84/docket-xg4.9/1198-dark-split/meta-pill-capped.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ac038582e000d37992aeb2a91cfde66c2bf42d84/docket-xg4.9/1198-dark-split/left-mark-ruled.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ac038582e000d37992aeb2a91cfde66c2bf42d84/docket-xg4.9/1198-dark-split/right-pill-banded.png?raw=true

**1198-dark-full** — Full-width List, dark theme. Compare `current`'s ~500 px unguided void against the 920 px cap + rules (`meta-pill-capped`), full-width hairline rules (`left-mark-ruled`), and alternating bands (`right-pill-banded`).

Image: https://github.com/rpmessner/docket/blob/ac038582e000d37992aeb2a91cfde66c2bf42d84/docket-xg4.9/1198-dark-full/current.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ac038582e000d37992aeb2a91cfde66c2bf42d84/docket-xg4.9/1198-dark-full/meta-pill-capped.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ac038582e000d37992aeb2a91cfde66c2bf42d84/docket-xg4.9/1198-dark-full/left-mark-ruled.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ac038582e000d37992aeb2a91cfde66c2bf42d84/docket-xg4.9/1198-dark-full/right-pill-banded.png?raw=true

**1198-light-full** — Full-width List, light theme. Checks hairline divider visibility, pill contrast, and alternating band legibility on the light palette.

Image: https://github.com/rpmessner/docket/blob/ac038582e000d37992aeb2a91cfde66c2bf42d84/docket-xg4.9/1198-light-full/current.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ac038582e000d37992aeb2a91cfde66c2bf42d84/docket-xg4.9/1198-light-full/meta-pill-capped.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ac038582e000d37992aeb2a91cfde66c2bf42d84/docket-xg4.9/1198-light-full/left-mark-ruled.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ac038582e000d37992aeb2a91cfde66c2bf42d84/docket-xg4.9/1198-light-full/right-pill-banded.png?raw=true

**658-light-narrow** — Narrow single-pane List (~644 px), light theme. `current` truncates 7 of 9 titles; `meta-pill-capped` and `left-mark-ruled` show 7 of 9 in full (and ~20+ more characters on the longest two); `right-pill-banded` shows 6 of 9 in full.

Image: https://github.com/rpmessner/docket/blob/ac038582e000d37992aeb2a91cfde66c2bf42d84/docket-xg4.9/658-light-narrow/current.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ac038582e000d37992aeb2a91cfde66c2bf42d84/docket-xg4.9/658-light-narrow/meta-pill-capped.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ac038582e000d37992aeb2a91cfde66c2bf42d84/docket-xg4.9/658-light-narrow/left-mark-ruled.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ac038582e000d37992aeb2a91cfde66c2bf42d84/docket-xg4.9/658-light-narrow/right-pill-banded.png?raw=true

## Review notes

- **Standards:** Reviewed diff against `399c833989b6ebd297c1913593ae1a082d5ae515` (4 files, throwaway mockup switch `MOCKUP_STYLE` + `input_tests::list_rows_shots`). Default `MOCKUP_STYLE == 0` preserves exact existing rendering and all 25 list tests pass unchanged. No blocking issues for the mockup round; prototype code is throwaway and must not be merged.
- **Spec / UX:** All three options fix F15's two major issues (composition: ~500 px unguided full-width gap; information density: duplicated status + per-row check + 35 px wasted date padding crushing narrow/split titles). `meta-pill-capped` also avoids `left-mark-ruled`'s colour-only dot reliance (F14) and gives ~70 px more title width than `right-pill-banded`. `meta-pill-capped` increases row height from 44 px to 48 px (fits ~10% fewer rows per viewport) and leaves margin right of 920 px on full-width windows. Brand lens skipped (no `mood.md`, `voice.md`, or `tokens.md`). Unverified in this round: text selection / drag-copy cell indexing in the new row layouts, keyboard focus ring on banded/ruled rows, `Waiting on you` pill width in `right-pill-banded`, and All-projects section headers with the 920 px cap.
- **Risk:** No persistence, wire format, or config changes. Prototype adds a `#[cfg(test)]` `AtomicU8` switch that will be discarded with the design branch.

## Verification and handoff

- Throwaway commit on `design/docket-xg4.9`: `f4c545decec6fa3af8f3df58e96d2d67dcd5cc71`
- Published assets commit on `pr-assets`: `ac038582e000d37992aeb2a91cfde66c2bf42d84` (all 16 local PNGs verified byte-for-byte against Git blobs)
- Recorded gate via `closeout.py gate docket-xg4.9` at `f4c545decec6fa3af8f3df58e96d2d67dcd5cc71` (no full product gate requested for design round):
  1. `git diff --check` — ok
  2. `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 /usr/sbin/mise exec -- cargo test -p docket-window --locked --lib list` — 25 passed, 0 failed
- No live scratch windows or child terminals started.

Next: once the owner picks an option on `docket-q-520f4db55b4544ea`, implement it cleanly on a fresh branch, keeping the List header's `Approved` item as today and updating `list_sign` / `selection` geometry tests for the chosen row layout.
