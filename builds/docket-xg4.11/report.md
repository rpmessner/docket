# Report: docket-xg4.11 — List header quiet legend and search shortcut

## What changed
Implemented the owner's approved design (`Quiet legend`, `docket-q-729afdaed9d0788d`) cleanly in production code on `feat/docket-xg4.11-list-header` (discarding the design round's throwaway `#[cfg(test)]` mockup):

- **`crates/docket-window/src/editor.rs`**:
  - Added private `SearchHint { placeholder: &'static str, shortcut: &'static str }` and `hint: Option<SearchHint>` (default `None` in `Editor::new`, keeping all non-List editors including `answered.rs` unchanged).
  - Added `Editor::search_hinted(theme, text, placeholder, shortcut, cx)` and `Editor::paint_search_hints(...)` to paint muted inline placeholder text on the left (`t.muted`, `min_w_0().truncate()`) and a bordered `20×20px` monospace shortcut keycap (`t.surface` fill, `1px` `t.control_border()` edge, `11px` `FontWeight::MEDIUM`, `t.muted`) pinned to the right edge when empty and unfocused.
  - Focusing the search box hides the `/` keycap while keeping the placeholder until text is entered; typing hides both; clearing via backspace restores the placeholder while focused; clearing via `Esc` or `Clear filters` restores both. The overlay paints before the caret `canvas` and does not block pointer clicks on the placeholder or keycap.
  - Extended `editor::tests::appearance_preserves_machine_wells_and_plain_search_backgrounds` to assert plain `Editor::search` leaves `hint == None`.
- **`crates/docket-window/src/list/view.rs`**:
  - Updated `Shell::prepare_search` to build the List search editor with `Editor::search_hinted(t, query, "Search ID or title", "/", cx)`.
  - Extracted `approved_legend(t)` and updated `Shell::list_heading` to render `List (N) · ✓ = Approved` as a quiet, non-interactive legend (`cursor_default()`, `13px` `Icon::Approved` in `t.color(State::Ready)`, muted `"·"` and `"= Approved"`, zero border/fill/click handler, preserving `crate::hit!("List Approved")`).
  - Removed the external `"Search ID or title  /"` label from `Shell::list_view` while keeping `"Enter opens first · Esc clears"` (and `"Enter opens first · Esc closes"` while reading) to the right of the search box.
  - Added unit test `list::view::tests::approved_legend_is_non_interactive_static_text`.
- **`crates/docket-window/src/input_tests.rs` & `crates/docket-window/src/input_tests/list_header.rs`**:
  - Added window-seam tests covering quiet legend geometry and click-is-noop (`Detail::Click { hit: None }`), inline placeholder and `/` keycap geometry inside the search box, focus/click/typing/backspace/`Esc`/`Clear filters` transitions, and env-gated `Request::Shot` evidence capture (`list_header_evidence_shots`).

## Evidence
- **Before / after whole-window `Request::Shot` captures (`harbour` made-up dataset, 8 open tickets + 1 open question, `1×` scale, `780px` height):**
  - Folder: `~/dev/utils/docket/builds/docket-xg4.11/evidence/`
  - Manifest: `~/dev/utils/docket/builds/docket-xg4.11/evidence/manifest.json`
  - Views (re-captured after the harness switch: `before` at the integration tip `55216cd4` without this change; `after` at branch head `5b7f4ff1`, which contains the `55216cd4` merge and the list-header commit `19f7c112`):
    - `docket-xg4.11/1198-dark`: `before-1198-dark.png` → `after-1198-dark.png`
    - `docket-xg4.11/1198-light`: `before-1198-light.png` → `after-1198-light.png`
    - `docket-xg4.11/658-dark`: `before-658-dark.png` → `after-658-dark.png`
    - `docket-xg4.11/658-light`: `before-658-light.png` → `after-658-light.png`
- **Match against approved `legend-keycap.png` pictures (`d52bb4706339fbc3a9e6b076194ad6ed4c2b8f10`):**
  - Inspected all 4 `after-*.png` renders visually against `~/dev/utils/docket-assets/docket-xg4.11/*/legend-keycap.png`: zero drift.
  - Byte comparison (`5b7f4ff1`): `after-658-dark.png` and `after-658-light.png` are byte-for-byte identical to the approved `legend-keycap.png` files; `after-1198-dark.png` and `after-1198-light.png` differ from the approved files only in the generated `harbour-q-*` ID in the right-hand Questions pane (visually checked: List pane identical).
- **UX critique (`ux-critique` on rendered `after-*.png` captures):**
  - **Visual hierarchy (`pass`):** `List` is the dominant top-left entry point; `(8) · ✓ = Approved` recedes cleanly in `t.muted`; moving `"Search ID or title"` into the box removes competition with the heading.
  - **Composition & Gestalt (`pass`):** Law of Proximity joins `· ✓ = Approved` into the `List (8)` metadata strip with consistent `8px` spacing; the search box reclaims ~`145px` cleanly at both `658px` and `1198px`.
  - **Typography (`pass`):** Existing theme scale tokens only (`14px` heading/input, `12px` `text_xs` legend/hints, `11px` monospace `MEDIUM` `/` keycap); no wrapping or truncation.
  - **Color & Contrast (`pass`):** All surfaces/inks/borders use contrast-verified `Theme` tokens (`t.muted` on `t.background`/`t.surface` ≥4.5:1, `t.control_border()` ≥3:1, `t.color(State::Ready)` ≥4.5:1).
  - **Information density (`pass`):** Preserves at-rest `Enter opens first · Esc clears` discoverability while hiding `/` on focus/input.
  - **Affordance (`pass`):** Static legend has zero interactive chrome (`cursor_default()`, no border/fill); `/` keycap uses a bordered monospace key badge inside the right edge of the input (Jakob's Law).
  - **Brand consistency:** Skipped (no `mood.md`, `voice.md`, or `tokens.md` in repo).
- **TDD RED → GREEN:**
  - **RED** (at `783567ea` before production edits): `cargo test -p docket-window --locked --lib list_header` failed both new tests (`missing List Approved separator` and `assertion failed: s.visible(placeholder)`).
  - **GREEN** (after edits): `cargo test -p docket-window --locked --lib list` (`37 passed; 0 failed`) and `cargo test -p docket-window --locked --lib editor` (`13 passed; 0 failed`), followed by the full workspace gate.

## Review findings per axis (`783567ea...19f7c112`; re-checked at `5b7f4ff1` after merging `55216cd4`: the list-header code is unchanged, and the gate passes at the new head)
- **Standards:** Ready.
  - *Fixed before commit:* Replaced two separate `Option<&'static str>` fields (`placeholder`, `shortcut_key`) with a single `Option<SearchHint>` struct to eliminate a Data Clump and prevent half-configured hint states; removed narrating step comments in `list_header.rs` (keeping only the GPUI `inset_0()` border-measurement note); ran `cargo fmt --all`. Zero `#[allow]`, zero `#[expect]`, zero new state-machine surfaces (pure display hint driven by existing `text.is_empty()` and `focused`).
  - *Open:* None.
  - *Declined to judge:* `crates/docket-window/src/machines/view/tickets.rs` remote ticket search box (out of scope per brief/design pack).
- **Spec (`docket-xg4.11`, `docket-q-729afdaed9d0788d`):** Ready.
  - *Fixed / verified:* Matches every requirement of the brief and all 4 approved `legend-keycap.png` pictures (`List (N) · ✓ = Approved` quiet non-interactive legend, inline `Search ID or title` placeholder with right-edge `/` keycap hidden while focused or typing, `Enter opens first · Esc clears` kept as pictured, no Approved filter added).
  - *Open:* None.
  - *Declined to judge:* `crates/docket-window/src/answered.rs` search box (intentionally left unchanged via plain `Editor::search`).
- **Risk:** Ready.
  - *Safety fact (Level 4 proof — tested by running code):* `Editor::new` sets `hint: None`, so all non-List `Editor` call sites take the early return in `paint_search_hints` with zero visual or behavioural change (`appearance_preserves_machine_wells_and_plain_search_backgrounds`), while clicking the `/` keycap or placeholder focuses the search editor and paints the caret above the overlay (`list_search_keycap_and_placeholder_follow_focus_typing_and_clear`, plus all 13 `editor` and 37 `list` tests and full workspace gate).
  - *Confirmed risks / Open:* None.
  - *Declined to judge:* None.

## Remaining work
None. Ready for coordinator close-out, PR publication, and merge.

## Commit SHA(s) and final gate output
- **Branch / HEAD:** `feat/docket-xg4.11-list-header` @ `5b7f4ff1f29e7c59c20c59a4a6235b359d8d3086`. Base: `55216cd4a2d6d4266d7ca045dde32e86126cc29e` (`origin/feat/docket-dnc.37.3-split-desk`, merged as `5b7f4ff1`; no conflicts). The list-header commit is `19f7c112904128cbcf06318d697dc2b6c1cbf57d`; `git diff 55216cd4 HEAD -- crates/docket-window` shows only the four list-header files (`editor.rs`, `list/view.rs`, `input_tests.rs`, `input_tests/list_header.rs`).
- **Scratch windows / child terminals:** None started. The temporary `before` worktree (`/tmp/xg411-before`, detached at `55216cd4`) was removed after capture.
- **Recaptures:** `after-*` from `5b7f4ff1`; `before-*` from `55216cd4` with only the shot test file (`list_header_evidence_shots`) copied in, product code untouched.
- **Final gate (run under `flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock timeout 3600` from `~/dev/utils/docket`):**
  - `python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.11 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`
  - Output: `check_gate docket-xg4.11: ok`, `gates feat/docket-xg4.11-list-header: ok`. Exit `0`.
  - Recorded in `builds/docket-xg4.11/gates.json` with `tip` `5b7f4ff1f29e7c59c20c59a4a6235b359d8d3086`.

## Try it
- **Preview / browser checks:** None (native GPUI desktop application; `## Browser checks: None.` in brief). Coordinator installs and relaunches `docket ui` on close-out.
- **Walkthrough / seed / video:** Not applicable; before/after headless whole-window `Request::Shot` evidence is saved in `~/dev/utils/docket/builds/docket-xg4.11/evidence/` with `manifest.json`.
