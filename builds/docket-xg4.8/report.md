# Report: docket-xg4.8 (Design round: mockups only)

## What changed
- Merged integration tip `41af53d4dc3314d3ba7587cb779dde485ad83262` (`origin/feat/docket-dnc.37.3-split-desk`, including `docket-xg4.23` Ring-and-slash shared styles) into `design/docket-xg4.8`.
- Confirmed on `41af53d4` that `e1bbd807` (`docket-xg4.23`) already landed the canonical status order (`Blocked`, `Ready`, `Building`, `Done`) and Ring-and-slash marks in `graph.rs::legend`, and reordered `graph/breadcrumb.rs::counts` to `Blocked`, `Ready`, `Building` with `state_mark_sized` (hollow green ring `○` for `Ready` instead of `Icon::Check`). Per coordinator guidance, continued this mockup round single-row (clear of `docket-xg4.26` and `docket-xg4.24`), applying the approved visual-system zero-count rule (muted plain text at `0`, tinted pill only above `0`) across every option while mocking up the remaining open F12 choices: compact-mode format and whether `Done` joins the toolbar.
- Added a throwaway `#[cfg(test)]` mockup harness and geometry verification test on `design/docket-xg4.8` (`crates/docket-window/src/graph.rs`, `crates/docket-window/src/graph/breadcrumb.rs`, `crates/docket-window/src/input_tests/board_lanes/breadcrumb.rs`). No product code is changed outside `#[cfg(test)]`.
- Wrote the design pack with passed skip tests, `ui-patterns` states/copy, and visual `ux-critique` findings at `~/dev/utils/docket/builds/docket-xg4.8/evidence/design-pack.md`.

## Evidence
- Worktree capture folder: `~/dev/utils/docket-graphtoolbar/.pi/design/docket-xg4.8`
- Design pack: `~/dev/utils/docket/builds/docket-xg4.8/evidence/design-pack.md`
- Published `pr-assets` commit: `df578592b7b5edee75f9d36b23869c3c89fac8c1` (all 16 published blobs verified byte-for-byte against the local PNGs via SHA-256)
- Capture details: real headless GPUI whole-window `Request::Shot` with `capture_motion` pinned to `false` and restored, 1× scale, `1198×760` default split pane (`SplitTickets`, ~756px Graph pane) and `658×760` narrow (`NarrowTickets`, 644px Graph pane), dark and light themes, made-up `DATA` fixture on epic `docket-k6f` (2 Blocked, 1 Ready, 0 Building, 2 Done). Visually inspected all 16 PNGs at full size; caught and fixed a 658px title-crush defect on Option C (`...`) by setting its responsive label threshold to `700px`.
- Geometry verification: `design_xg4_8_geometry_holds_for_all_options` passes `check_row` across `480, 548, 550, 658, 1198` (full) and `1198` (`SplitTickets`) for all three options with all four statuses non-zero (`bwbrd`).
- No scratch windows or child terminals were started.

### Option → change mapping

All four change views (`graph-1198-split-dark`, `graph-1198-split-light`, `graph-658-dark`, `graph-658-light`) compare `today.png` (`41af53d4` baseline) against three single-row options that all use Ring-and-slash marks in Board order and follow `docs/specs/visual-system.md` (muted plain text at `0`, tinted pills only above `0`, no stray parentheses around bare numbers):

- **`today.png` (`41af53d4` baseline)**: `[⊘ (2)] [○ (1)] [◔ (0)]` — stray parentheses around bare numbers, amber pill wash on `0`, `Done` omitted, words only at `width >= 900` (never in split pane).
- **Option A — `icon-count-open.png`**: 3 open statuses (`Blocked`, `Ready`, `Building`). Compact (`< 900px`, both 1198 split and 658): `[⊘ 2] [○ 1]  ◔ 0`. Wide (`>= 900px`): `[⊘ 2 Blocked] [○ 1 Ready]  ◔ 0 Building`. Compact ~94px footprint (~27px narrower than `today`), keeping `Recover interrupted imports…` at 1198 split and `Recover…` at 658.
- **Option B — `icon-count-all.png`**: All 4 statuses (`Blocked`, `Ready`, `Building`, `Done`), matching Board, List, and Graph legend 1:1. Compact (`< 900px`): `[⊘ 2] [○ 1]  ◔ 0  • 2` (`Done` and zeros as calm muted plain text). Wide (`>= 900px`): `[⊘ 2 Blocked] [○ 1 Ready]  ◔ 0 Building  • Done (2)`. ~118px footprint (still slightly narrower than `today`'s 121px), keeping `Recover interrupted imports…` at 1198 split and `Recover…` at 658.
- **Option C — `labelled-open.png`**: 3 open statuses with the label breakpoint lowered from `900px` to `700px`. At 1198 split pane (~756px) and wider: `[⊘ 2 Blocked] [○ 1 Ready]  ◔ 0 Building` (word labels directly in the toolbar, zero recall needed, `Recover…` title stays readable). At 658 narrow (644px): degrades gracefully to `[⊘ 2] [○ 1]  ◔ 0` so the epic title never collapses to `…`.

Changes covered (4 views × 4 files = 16 pictures):
- `graph-1198-split-dark`: default 1198 split pane, dark theme (`today.png`, `icon-count-open.png`, `icon-count-all.png`, `labelled-open.png`)
- `graph-1198-split-light`: default 1198 split pane, light theme (`today.png`, `icon-count-open.png`, `icon-count-all.png`, `labelled-open.png`)
- `graph-658-dark`: narrow 658 window, dark theme (`today.png`, `icon-count-open.png`, `icon-count-all.png`, `labelled-open.png`)
- `graph-658-light`: narrow 658 window, light theme (`today.png`, `icon-count-open.png`, `icon-count-all.png`, `labelled-open.png`)

### Pinned captures (16 images, evidence order)

Image: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-xg4.8/graph-1198-split-dark/today.png?raw=true
Image: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-xg4.8/graph-1198-split-dark/icon-count-open.png?raw=true
Image: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-xg4.8/graph-1198-split-dark/icon-count-all.png?raw=true
Image: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-xg4.8/graph-1198-split-dark/labelled-open.png?raw=true
Image: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-xg4.8/graph-1198-split-light/today.png?raw=true
Image: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-xg4.8/graph-1198-split-light/icon-count-open.png?raw=true
Image: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-xg4.8/graph-1198-split-light/icon-count-all.png?raw=true
Image: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-xg4.8/graph-1198-split-light/labelled-open.png?raw=true
Image: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-xg4.8/graph-658-dark/today.png?raw=true
Image: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-xg4.8/graph-658-dark/icon-count-open.png?raw=true
Image: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-xg4.8/graph-658-dark/icon-count-all.png?raw=true
Image: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-xg4.8/graph-658-dark/labelled-open.png?raw=true
Image: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-xg4.8/graph-658-light/today.png?raw=true
Image: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-xg4.8/graph-658-light/icon-count-open.png?raw=true
Image: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-xg4.8/graph-658-light/icon-count-all.png?raw=true
Image: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-xg4.8/graph-658-light/labelled-open.png?raw=true

## Recommendation
Recommend **Option B (`icon-count-all`: `[⊘ 2] [○ 1]  ◔ 0  • 2` compact / `[⊘ 2 Blocked] [○ 1 Ready]  ◔ 0 Building  • Done (2)` wide)**:
- Gives exact 1:1 status parity (`Blocked`, `Ready`, `Building`, `Done`) across Board, List, Graph toolbar, and Graph legend — every ticket in the epic is accounted for at a glance.
- Still fits in ~118px (slightly narrower than `today`'s 121px `⊘ (2) ○ (1) ◔ (0)`), so adding `Done` costs zero epic title width at both 1198 split and 658 narrow.
- Keeps active work (`Blocked`, `Ready`, `Building > 0`) prominent in tinted pills while `0` and `Done` recede into calm muted plain text, matching `docs/specs/visual-system.md` Decision 4.
- Scales cleanly into `docket-xg4.26` (when the two-row toolbar gives counts their own row, all four labels `2 Blocked · 1 Ready · 0 Building · Done (2)` fit effortlessly without competing with the title).

Alternatives:
- Pick **Option A (`icon-count-open`)** if you want the toolbar to track only open work (`Blocked`, `Ready`, `Building`) and give the single-row title an extra ~24px of breathing room.
- Pick **Option C (`labelled-open`)** if you want explicit status words (`2 Blocked`, `1 Ready`, `0 Building`) on the default 1198 split desk right now, accepting ~115px less single-row title width until `docket-xg4.26` lands (with clean icon+count fallback at 658).

## Review findings (against `41af53d4dc3314d3ba7587cb779dde485ad83262`, merged from original base `f6b8c4e641655e3f460219efac7112562e2883a9`)
- **Standards**: No open issues. Fixed during review: replaced `thread_local!`/`Cell` and `#[cfg(not(test))]` with a `#[cfg(test)]` field directly on `graph::Viewport` and free helpers `compact_width`/`toolbar_counts`, and collapsed duplicate match arms (`match_same_arms`). Verified with `cargo fmt --all --check`, `cargo clippy -p docket-window --lib --tests --locked` (`CARGO_BUILD_WARNINGS=deny`, zero warnings), `scripts/lint_floor.py` (68 entries, 6 crates), and `scripts/guard-text.sh` (1302 tests, 0 expectations).
- **Spec (`docket-xg4.8` / F12 + `docs/specs/visual-system.md` + coordinator direction)**: No open issues for the mockup round. All 16 captures use `41af53d4` Ring-and-slash shared styles, keep a single-row toolbar clear of `docket-xg4.26` and `docket-xg4.24`, apply muted plain text at `0` and tinted pills only above `0` across every option, cover `658` and `1198` split pane in dark and light, and verify geometry across all widths (`480`–`1198` full and split). Implementation-round note: updating `counts()` directly will apply the chosen option to both `focus_bar` and the epic jump menu (`graph/breadcrumb/jump.rs`), and the build round should add regression tests asserting toolbar/legend order, Ready mark parity with List, and muted zero-count styling.
- **Risk**: No issues. Mockup-only diff touches no persistence, wire formats, public APIs, shared config, or concurrency. Non-test builds compile with zero warnings and identical runtime behaviour (`toolbar_mockup` is `#[cfg(test)]` only).

## Remaining work
- Owner picks between Option A (`icon-count-open`), Option B (`icon-count-all`, recommended), and Option C (`labelled-open`).
- Implementation round applies the picked option to `graph/breadcrumb.rs::counts` (covering both `focus_bar` and `jump.rs`), adds regression tests for toolbar/legend status order, Ready mark parity with List, and zero-count muted styling, and runs the full Rust gate.

## Commit
- `14e53d993c9998155edd02017bb99d7272fb4da0` on `design/docket-xg4.8` (`design(docket-xg4.8): add throwaway mockup harness for Graph toolbar status counts`)

## Final gate
No full gate in this mockup-only round. Recorded focused gates at passing HEAD `14e53d993c9998155edd02017bb99d7272fb4da0` via `closeout.py gate`:
- `/usr/sbin/mise exec -- cargo fmt --all --check` — pass
- `python3 scripts/lint_floor.py guard/lints.floor.toml Cargo.toml` — pass (`lint floor ok (68 entries, 6 crates)`)
- `scripts/guard-text.sh` — pass (`text guard ok (1302 tests, 0 expectations)`)
- `timeout 600 nice -n 19 env CARGO_BUILD_JOBS=4 CARGO_BUILD_WARNINGS=deny /usr/sbin/mise exec -- cargo clippy -p docket-window --lib --tests --locked` — pass (0 warnings)
- `timeout 600 nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 /usr/sbin/mise exec -- cargo test -p docket-window --locked --lib input_tests::board_lanes::breadcrumb` — pass (`10 passed; 0 failed`)
- `closeout.py gate` output:
  - `check_gate docket-xg4.8: ok`
  - `gates design/docket-xg4.8: ok`
