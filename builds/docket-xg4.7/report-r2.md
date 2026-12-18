# Report: docket-xg4.7 (Build — Quiet close)

Captured: 20a275bb2f500a0759ac8e7eacf4417d186e349e 36f661c6b80f5d419beac5355c654d8b41ebd583

## What changed
Implemented the owner-picked **Quiet close** Backlog row layout (`docket-q-9a71ca329a261248`) across every Backlog row variant (per repo and All projects):

- [crates/docket-window/src/backlog.rs](file://~/dev/utils/docket-backlogquiet/crates/docket-window/src/backlog.rs):
  - Added shared `action_column()` (`156px` vertical right rail, `6px` gap) and top-aligned `backlog_row` (`items_start`).
  - Replaced legacy `t.button` row controls in `kept_actions` with `backlog_button` built through `crate::kit` (`Primary`, `Secondary`, `DestructiveSecondary`, `QuietLink`):
    - Standalone rows: full-width `kit::primary` `Approve` (`32px`) above quiet underlined `Close as stale` (`kit::Kind::Link`, `t.colors[2]` destructive hover hue, `26px` height, `2px` extra top margin, transparent rest background/border, `t.muted` ink).
    - Epic-child rows: full-width `kit::primary` `Use epic approval` (`32px`) above full-width `kit::secondary` `Approve` (`32px`) above quiet underlined `Close as stale`.
    - `State::Confirming`: full-width `Cancel` (`Secondary`) above `Confirm close` (`DestructiveSecondary`, `t.colors[2]` border/ink) inside the same `156px` rail.
  - Cleaned dead `Approve` / `Close as stale` / `Use epic approval` branches from `row_button` (non-Backlog-row callers `Park`, `Confirm`, `Cancel`, `Close epic`, `Undo`, `Dismiss` remain unchanged).
- [crates/docket-window/src/backlog/notice.rs](file://~/dev/utils/docket-backlogquiet/crates/docket-window/src/backlog/notice.rs):
  - Updated `locked_button` to use `crate::kit::control` (`Kind::Secondary`, `t.needs_you` hue/border/ink, `t.background` fill, `w_full`, `px(10.)`, `flex_row_reverse` with 14px lock SVG) so incomplete-proposal rows align cleanly in the shared `156px` right rail above quiet `Close as stale`.
- [crates/docket-window/src/go/new.rs](file://~/dev/utils/docket-backlogquiet/crates/docket-window/src/go/new.rs):
  - Updated `new_actions` when `backlog == true` (`New, not decided` rows inside Backlog) to use `crate::backlog::action_column()` with full-width `kit::primary` (`Approve` / `Approve epic + N`) above full-width `kit::secondary` (`Keep in Backlog`). Work approvals (`backlog == false`) remain unchanged.
- [crates/docket-window/src/input_tests/backlog_layout.rs](file://~/dev/utils/docket-backlogquiet/crates/docket-window/src/input_tests/backlog_layout.rs) & [crates/docket-window/src/input_tests.rs](file://~/dev/utils/docket-backlogquiet/crates/docket-window/src/input_tests.rs):
  - Added window input tests through real rendering verifying right-rail alignment, top alignment, button geometry, and rendered pixel fills/inks across standalone, epic-child, `New, not decided`, locked incomplete-proposal, and confirming-close rows in both per-repo and All projects views, dark/light themes, and `658`/`1198` widths.
  - Added `backlog_quiet_close_captures` (`Request::Shot` harness gated by `DOCKET_BACKLOG_SHOTS`).
- [crates/docket-window/src/input_tests/new_decisions/grouped.rs](file://~/dev/utils/docket-backlogquiet/crates/docket-window/src/input_tests/new_decisions/grouped.rs):
  - Updated `grouped_measures` geometry assertion for the stacked `156px` right column (`a.left() == b.left() && a.right() == b.right() && a.bottom() < b.top() && b.right() < px(width) && b.bottom() <= row.bottom()`).

## Evidence

### Captures (`Request::Shot`, made-up `harbour`/`lantern` repos)
Captured: 20a275bb2f500a0759ac8e7eacf4417d186e349e 36f661c6b80f5d419beac5355c654d8b41ebd583

- Manifest: [manifest.json](file://~/dev/utils/docket/builds/docket-xg4.7/evidence/manifest.json)
- Changes (each with a distinct Before at `20a275bb2f500a0759ac8e7eacf4417d186e349e` and After at `36f661c6b80f5d419beac5355c654d8b41ebd583`, all 8 PNGs visually inspected):
  - `docket-xg4.7/1198-dark`: `1198-dark-before.png` → `1198-dark-after.png`
  - `docket-xg4.7/1198-light`: `1198-light-before.png` → `1198-light-after.png`
  - `docket-xg4.7/658-dark`: `658-dark-before.png` → `658-dark-after.png`
  - `docket-xg4.7/658-light`: `658-light-before.png` → `658-light-after.png`

### TDD (RED → GREEN)
- **Slice 1 (`Kept in Backlog` standalone & epic-child rows):**
  - **RED:** `cargo test -p docket-window --locked backlog_layout` failed at `backlog_layout.rs:206` (`harbour-12 approve width: left: 76px, right: 156px`).
  - **GREEN:** After updating `backlog.rs`, `quiet_close_aligns_standalone_and_epic_child_rows` passed across `[658, 1198] × [Dark, Light] × [per-repo, All projects]`.
- **Slice 2 (`New, not decided`, locked incomplete-proposal, and confirming-close rows):**
  - **RED:** `cargo test -p docket-window --locked new_locked_and_confirming_rows_share_the_backlog_right_column` failed at `backlog_layout.rs:351` (`new approve rail left: left: 543px, right: 595px`).
  - **GREEN:** After updating `go/new.rs` and `backlog/notice.rs`, `new_locked_and_confirming_rows_share_the_backlog_right_column` passed; updating `grouped_measures` brought all 40 `new_decisions` / `backlog` / `reader_park` tests green.
- **Additional visual checks:** Inspected rendered offscreen captures of `grouped_counts` (`New, not decided` rows) and `wake::backlog::locked` (locked `[lock] Use epic approval` + `[lock] Approve` rows); zero clipping or overflow inside the `156px` column.

## Review findings (against `6424850ba2a0b2bfa6d5fd8642c4fd55a492d6a7` / merged tip `20a275bb2f500a0759ac8e7eacf4417d186e349e`)

### Standards
- **Findings:** None (fixed initial test-only pedantic clippy lints in `backlog_layout.rs` — `let_underscore_drop`, `many_single_char_names`, `arithmetic_side_effects`, `unreachable`, `too_many_lines` — before committing). Zero `#[allow]`, zero `#[expect]`, zero `unsafe`. Every Backlog row control goes through `crate::kit`. State machine transitions in `backlog.rs` remain declared in `docket_fsm::machine!`.
- **Declined to judge:** `.unwrap()` in `input_tests/backlog_layout.rs` (explicitly permitted by `clippy.toml` `allow-unwrap-in-tests = true`).
- **Verdict:** Ready.

### Spec (`docket-xg4.7`, `docket-q-9a71ca329a261248`, `design-pack.md`, `visual-system.md`)
- **Findings:** None. Every Backlog row (per repo and All projects; standalone, epic child, `New, not decided`, incomplete proposal, confirming close) shares one top-aligned `156px` right-hand column with full-width primary/secondary approval buttons and quiet underlined `Close as stale` below, matching all 4 picked `right-quiet-close` pictures. Work approvals (`backlog == false`), Timeline, Epic close, and ticket files were left untouched.
- **Declined to judge:** `park_message` write-failure `Dismiss` banner button (not part of Backlog row actions).
- **Verdict:** Ready.

### Risk
- **Findings:** None. No persistence, wire format, public API, shared config, or concurrency changes.
- **Safety facts proven by running code:**
  1. `new_actions(..., backlog = false)` keeps horizontal natural-width layout and `NewApprove`/`NewKeep` keyboard handlers; verified by `new_backlog_decisions`, `grouped_work_approvals`, `proposal_layout`, `proposal_refresh_and_scroll`, and full workspace suite.
  2. Dead label branches removed from `row_button` are unused by remaining callers (`git grep row_button` confirms only `Park`, `Confirm`, `Cancel`, `Close epic`, `Undo`, `Dismiss`); verified by `reader_park`, `finished`, and full workspace suite.
  3. Existing hit/focus contracts on Backlog buttons are preserved across `backlog_button`, `locked_button`, and `new_actions`; verified by all 40 Backlog/decision/reader-park tests and full workspace suite.
- **Declined to judge:** None.
- **Verdict:** Ready.

## Remaining work
None.

## Commits & sessions
- **Branch:** `feat/docket-xg4.7-quiet-close` in `~/dev/utils/docket-backlogquiet`
- **Integration tip merged:** `20a275bb2f500a0759ac8e7eacf4417d186e349e` (`origin/feat/docket-dnc.37.3-split-desk`)
- **Commits:**
  - `ae1c267303d44ff7e7ff209282cd86a5d266b821` — `feat(docket-xg4.7): unify Backlog actions into Quiet close right column`
  - `b573f20a2899cff065b829362fae7b7b8a2a0680` — `Merge remote-tracking branch 'origin/feat/docket-dnc.37.3-split-desk' into feat/docket-xg4.7-quiet-close`
  - `36f661c6b80f5d419beac5355c654d8b41ebd583` — `Merge remote-tracking branch 'origin/feat/docket-dnc.37.3-split-desk' into feat/docket-xg4.7-quiet-close`
- **Final HEAD:** `36f661c6b80f5d419beac5355c654d8b41ebd583`
- **Child terminals / scratch windows:** None started; verified no scratch `docket` windows remain.

## Final gate
Recorded at HEAD `36f661c6b80f5d419beac5355c654d8b41ebd583` (base `20a275bb2f500a0759ac8e7eacf4417d186e349e`) in `~/dev/utils/docket/builds/docket-xg4.7/gates.json`:
- **Command:** `flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock bash -c 'cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.7 --gate "nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh"'`
- **Recorded gate command:** `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` (exit `0`)
- **Output:**
  ```
  check_gate docket-xg4.7: ok
  gates feat/docket-xg4.7-quiet-close: ok
  ```

## Try it
- **Browser checks / preview:** None (`Browser checks: None` — native GPUI desktop window; no `devserve` web preview or `walkthrough` video applies).
- **Desktop check:** Build/run `docket ui` from `~/dev/utils/docket-backlogquiet`, switch to **All projects** (or any repo with parked tickets) and open **Backlog** to confirm standalone, epic-child, `New, not decided`, locked, and confirming rows all share the top-aligned `156px` right action column with quiet underlined `Close as stale`.
