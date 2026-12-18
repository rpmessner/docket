# Report: docket-xg4.9 (build round 2)

Tickets: docket-xg4.9
Design: docket-xg4.9 docket-q-520f4db55b4544ea 6ba12db812afccd724ff6ec4eb4237a21908c77650707ff8226aadcb9c7247dc Pill by the ID
Visual change: docket-xg4.9/1198-dark-split: Split List rows show status once as a pill beside the ticket ID, per-row ✓ beside the pill on Go rows only, thin hairline row dividers, right-aligned dates, and full titles instead of truncating the longest rows.
Visual change: docket-xg4.9/1198-dark-full: Full-width dark List rows cap width at 920 px with hairline dividers so priority and dates stay near the title.
Visual change: docket-xg4.9/1198-light-full: Full-width light List rows cap width at 920 px with readable tinted status pills, dark-green Go checks on approved rows only, and subtle hairline dividers.
Visual change: docket-xg4.9/658-light-narrow: Narrow light List reclaims title width so 7 of 9 titles fit in full while keeping status pills and Go checks inline on the metadata line.

## What changed

Implemented the owner's pick **Pill by the ID** (`docket-q-520f4db55b4544ea`) updated with the owner's follow-up decision on `docket-q-47ba34309963dc9a` ("Keep the check. Build Pill by the ID, but keep the per-row ✓ beside the status pill on rows with Go only, and keep the header legend."):

- `crates/docket-window/src/list/view.rs`:
  - Removed the leading `state_mark` / `Theme::spot` column, the middle 72 px status text column, and the fixed 15 px right-hand approval slot from `Shell::list_row`.
  - Updated `ticket_text` to place `t.pill(color)` (`cell(1)`) at the start of line 2, followed by `ApprovalSign` (`Icon::Approved` at 14 px matching the `List Approved` header legend) **only when the row has Go**, followed by `<id> · <epic>` (`cell(2)`) with `number::list_overlay` preserved.
  - Updated `ApprovalTip` to anchor `LeftCenter` at `sign.right_center()` (+6 px offset) with `max_w` bounded by viewport width so hovering the inline check mark never clips at the left edge or overlaps the status pill, priority, or dates.
  - Capped both `Entry::Ticket` and `Entry::Section` rows at `max_w(px(920.))` and `h(px(48.))`, added `1 px` hairline dividers (`t.border` at 45% opacity), kept `List Approved` in `list_heading` unchanged, highlighted `P0`/`P1` in `t.foreground` (`w(px(22.))`), and right-aligned dates in `w(px(98.))`.
- `crates/docket-window/src/input_tests/list_sign.rs`:
  - Updated `list_sign_geometry` and `list_sign_hover_and_navigation` for the 48 px row height (47 px inner `inset_0()` box + 1 px hairline rule), 920 px cap, inline status pill, per-row `List sign` beside the pill on Go rows only (and zero blank gap on non-Go rows), right-aligned dates, right-anchored tooltip, and epic reveal.
  - Added `list_row_drag_selection` verifying drag-selecting text on local List rows (pill and metadata) copies without opening the row.
  - Added `list_rows_shots` (`DOCKET_LIST_PILL_SHOTS` / `DOCKET_LIST_PILL_STAGE`) with pinned dark/light themes for reproducible whole-window `Request::Shot` captures across all four changes.
- `crates/docket-window/src/input_tests/kit.rs`:
  - Updated `rail_measure_list` for the `[title, status, meta, priority, age, changed]` cell order and reclaimed title limit.
  - Updated `rail_keyboard` viewport height from `717.` to `760.` so the 9th virtualized row (`docket-dnc.37.17`) remains visible at `48 px` row height.

## Evidence

Captured: 20a275bb2f500a0759ac8e7eacf4417d186e349e 4f5174058f3538d89a5e6c25c2b614c5a38fe422

Manifest: `~/dev/utils/docket/builds/docket-xg4.9/evidence/manifest.json`
Folder: `~/dev/utils/docket/builds/docket-xg4.9/evidence/`

- `docket-xg4.9/1198-dark-split`: `1198-dark-split-before.png` → `1198-dark-split-after.png` (`1198×860`)
- `docket-xg4.9/1198-dark-full`: `1198-dark-full-before.png` → `1198-dark-full-after.png` (`1198×860`)
- `docket-xg4.9/1198-light-full`: `1198-light-full-before.png` → `1198-light-full-after.png` (`1198×860`)
- `docket-xg4.9/658-light-narrow`: `658-light-narrow-before.png` → `658-light-narrow-after.png` (`658×860`)

TDD verification:
- **RED**: Restored `crates/docket-window/src/list/view.rs` to base and ran `cargo test -p docket-window --locked --lib -- list_sign rail_measure_list`; confirmed expected failures (`list_sign_geometry`: `44px != 48px`, `rail_measure_list`: `cells[2]` lookup, `list_sign_hover_and_navigation`: sign/tooltip geometry).
- **GREEN**: Implemented `crates/docket-window/src/list/view.rs`, passed all focused tests (`list_sign`, `rail_measure_list`, `rail_keyboard`, `list_row_drag_does_not_open`, `row_reflow`, `input_tests::list`), and passed the full workspace gate.

## Review findings

Reviewed `git diff f6b8c4e641655e3f460219efac7112562e2883a9...HEAD` (and verified `git diff 20a275bb2f500a0759ac8e7eacf4417d186e349e...4f5174058f3538d89a5e6c25c2b614c5a38fe422` touches only `list/view.rs`, `input_tests/list_sign.rs`, and `input_tests/kit.rs`):

- **Standards (Ready):**
  - Fixed Minor: removed unused `_width` parameter on `check_reveal` and narrating comment in `list_sign.rs` (`f02785a0`), fixed `clippy::field_reassign_with_default` in `shot_session`, and pinned dark/light themes in `list_rows_shots` (`b510dd00`).
  - Open: none. No new `#[allow]`/`#[expect]`, no `float_arithmetic` or `arithmetic_side_effects`, no state-machine violations.
- **Spec (Ready):**
  - Matches `docket-xg4.9`, `docket-q-520f4db55b4544ea` (Pill by the ID), `docket-q-47ba34309963dc9a` (keep per-row `✓` beside status pill on Go rows only and keep header legend), and `docs/specs/visual-system.md` rules touching this screen (status pill uses word + colour via `t.pill(color)` with ≥ 4.5:1 contrast via `Theme::wash`, no pill hover/focus stop of its own). Remote machine list rows (`machines/view/tickets.rs`) left untouched.
  - Open: none.
- **Risk (Ready):**
  - No persistence, wire format, public API, shared config, or concurrency changes.
  - Verified cross-module safety facts by running code: `Pane::List` cell order (`0..5`) verified by `list_sign_geometry`, `rail_measure_list`, and `list_row_drag_selection`; `number::list_overlay` epic reveal verified by `check_reveal`, `epic_keyboard_reveal_and_compact_copy`, and `wake::reflow::row_reflow`; `uniform_list` height consistency (`48 px`) kept in sync across `Entry::Section` and `Entry::Ticket`.
  - Open: none.

## Commits

Branch: `feat/docket-xg4.9-list-pills` (worktree `~/dev/utils/docket-listpills`)

- `5a9c67b2` — `feat(docket-xg4.9): put List status pill and Go check beside ticket ID`
- `f02785a0` — `test(docket-xg4.9): remove unused param and redundant comment in list_sign`
- `eddc6778` — `Merge remote-tracking branch 'origin/feat/docket-dnc.37.3-split-desk' into feat/docket-xg4.9-list-pills`
- `b510dd00` — `test(docket-xg4.9): pin dark and light themes in list_rows_shots`
- `276d8451` — `test(docket-xg4.9): give rail_keyboard room for 9th row at 48px height`
- `02631b25` — `Merge remote-tracking branch 'origin/feat/docket-dnc.37.3-split-desk' into feat/docket-xg4.9-list-pills`
- `eb6ab279` — `Merge remote-tracking branch 'origin/feat/docket-dnc.37.3-split-desk' into feat/docket-xg4.9-list-pills`
- `4f517405` — `Merge remote-tracking branch 'origin/feat/docket-dnc.37.3-split-desk' into feat/docket-xg4.9-list-pills` (HEAD: `4f5174058f3538d89a5e6c25c2b614c5a38fe422`)

## Final gate

Recorded via `closeout.py gate docket-xg4.9` under `flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock` at passing HEAD `4f5174058f3538d89a5e6c25c2b614c5a38fe422` (base `20a275bb2f500a0759ac8e7eacf4417d186e349e`):

1. `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` — exit `0` (`check_gate docket-xg4.9: ok`, `gates feat/docket-xg4.9-list-pills: ok`)

## Remaining work

None. No scratch windows or child terminals were started.

## Try it

Browser checks: None (native GPUI desktop window; no devserve preview or browser walkthrough).
To inspect locally from `~/dev/utils/docket-listpills`, build and launch `docket ui` on a test workspace and open the List tab across split, full-width, and narrow widths (dark and light themes), or regenerate the synthetic before/after shots via `DOCKET_LIST_PILL_SHOTS=<dir> DOCKET_LIST_PILL_STAGE=after cargo test -p docket-window --locked --lib -- input_tests::list_sign::list_rows_shots --exact`.
