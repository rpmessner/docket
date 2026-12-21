# Report: docket-2ht.6 (Implementation — Footer popover, merged with latest integration tip)

Captured: 67668606b50646939b06fc6cc4eb2d8d0122e616 a7305dd3a2c0e48e466dff8647f614f135444bf1

## What changed

Merged `origin/feat/docket-dnc.37.3-split-desk` through `67668606b50646939b06fc6cc4eb2d8d0122e616` (including `docket-iim` update pill/relaunch, `docket-56b` edit menu, `docket-xg4.3`–`xg4.9`/`xg4.14`, PR 344 request button, and PR 350 scroll edge cue) into `feat/docket-2ht.6-checkins`, keeping both `docket-iim` and `docket-2ht.6` behaviours intact, moved `design-pack.md` into `evidence/design-pack.md`, recaptured all 14 Before/After evidence PNGs at `67668606b50646939b06fc6cc4eb2d8d0122e616` and `a7305dd3a2c0e48e466dff8647f614f135444bf1`, and passed the full gate under `flock`.

Summary of `docket-2ht.6` + merge integration:

- **Merge resolutions (`crates/docket-window/src/view.rs`, `crates/docket-window/src/lib.rs`, `scripts/updater_schedule.py`)**:
  - `crates/docket-window/src/view.rs`: Preserved `docket-iim`'s `sync_update_saving(cx)` and machine-bar update pill, `docket-56b`'s far-machine context menu and `prepare_editors(t, window, cx)`, and `docket-2ht.6`'s `self.checkins.close()` on far-machine switch, `prepare_local`, footer trigger, and upward popover.
  - `crates/docket-window/src/lib.rs`: Preserved both `docket-iim`'s `observed_update` polling and `docket-2ht.6`'s check-ins relative-age refresh via `Shell::needs_time_refresh` (keeping `Shell::poll` under `clippy::too_many_lines` with zero `#[expect]` attributes).
  - `scripts/updater_schedule.py`: Preserved both `docket-iim`'s `now` clock injection, staged candidate reload, and `relaunch()` handoff alongside `docket-2ht.6`'s `_report_checkin()` outbound delivery and `PendingReports` retry queue.
- **Core check-in reconciliation and private desktop registry (`crates/docket-core/src/checkins.rs`, `crates/docket-platform/src/lib.rs`)**:
  - `docket_fsm::machine!` check-in reconciliation machine (`NoneEnrolled`, `Updating`, `Failed`, `Current`, `Stale` × 8 events = 40 pairs), `#[serde(deny_unknown_fields)]` schema v1 validation, `(enrollment_id, attempt_id)` deduplication (64-entry cap), monotonic `accepted_success_generation` guard (delayed failures never replace `Current` and record `ignored_late_failure`), 15-minute staleness timeout (`Stale`, never `Current`), and private `0600` locked atomic storage (`<data_dir>/checkins.json` + `checkins.lock`).
- **Desktop CLI & viewer reporting (`crates/docket-cli/src/checkins.rs`, `scripts/updater_checkins.py`, `scripts/enrollment.py`)**:
  - `docket updater check-in --json`, `docket updater check-ins --json`, and `docket updater check-in-table --json`.
  - Viewer derived `enrollment_id`, `0600` `<updater_root>/pending-reports.json` failure persistence + post-recovery flush, and pinned-desktop Herdr `hc exec` stdin transport.
- **Desktop window Footer popover (`crates/docket-window/src/checkins.rs`, `model.rs`, `builds.rs`, `shot.rs`)**:
  - Footer `Check-ins: N <worst state>` button beside `Build limit` with 1px divider, upward `kit::menu_panel` popover, `theme.rs` role colors, `max_h(320px)` scrollable fleet list, mutual exclusion with `limit_controls`, keyboard Tab/Enter + `Escape` focus restoration, outside-click dismissal, non-blocking unreadable-registry notice, and no retry or relaunch buttons.

## Evidence

- **Captured**: `Captured: 67668606b50646939b06fc6cc4eb2d8d0122e616 a7305dd3a2c0e48e466dff8647f614f135444bf1`
- **Manifest**: `~/dev/utils/docket/builds/docket-2ht.6/evidence/manifest.json`
- **Design pack (moved for publish)**: `~/dev/utils/docket/builds/docket-2ht.6/evidence/design-pack.md`
- **Captures directory**: `~/dev/utils/docket/builds/docket-2ht.6/evidence/` (14 PNGs recaptured via `Request::Shot`, 1x scale, visually inspected)

| Change | Viewport / Theme | Before (`67668606`) | After (`a7305dd3`) |
| --- | --- | --- | --- |
| `docket-2ht.6/all-current` | 1198×810 Dark | `all-current-before.png` | `all-current-after.png` |
| `docket-2ht.6/updating` | 658×810 Light | `updating-before.png` | `updating-after.png` |
| `docket-2ht.6/failed` | 1198×810 Dark | `failed-before.png` | `failed-after.png` |
| `docket-2ht.6/delayed-failure` | 1198×810 Light | `delayed-failure-before.png` | `delayed-failure-after.png` |
| `docket-2ht.6/missed-checkin` | 658×810 Dark | `missed-checkin-before.png` | `missed-checkin-after.png` |
| `docket-2ht.6/none-enrolled` | 658×810 Light | `none-enrolled-before.png` | `none-enrolled-after.png` |
| `docket-2ht.6/closed-failed` | 658×810 Dark | `closed-failed-before.png` | `closed-failed-after.png` |

## Review findings

- **Standards**:
  - *Fixed*: Unix `0600` lock/atomic helpers live in `docket-platform` (`platform_names_stay_in_platform` passes); all check-in panel transitions route through `step()` (`Event::Dismiss`); core check-in FSM models `Event::StaleGeneration`/`Effect::RecordSeen` explicitly; `Shell::prepare_local`, `popover_header`, and `Shell::needs_time_refresh` keep functions within `clippy::too_many_lines` at 0 `#[expect]` attributes (`text guard ok (1215 tests, 0 expectations)`).
  - *Open*: None.
- **Spec (`docket-2ht.6`, `docket-q-63594fd8262ea255`, `evidence/design-pack.md`, `docs/specs/bootstrap.md` decisions 5–7)**:
  - *Fixed*: Footer check-ins trigger collapses to icon-only when a coordinator warning crowds `< 1060px`; `SchedulePoller` reports `rollback` failures before re-raising `RollbackFailed`; merged cleanly with `docket-iim` update pill and relaunch so both share the window and updater schedule without conflict.
  - *Open*: None.
- **Risk**:
  - *Safety fact & proof (Level 4)*: Exclusive sibling lock `<data_dir>/checkins.lock` + `0600` tempfile `fsync` + atomic rename (`crates/docket-cli/tests/checkins.rs::concurrent_checkins_preserve_every_machine_without_corruption` passes across 6 concurrent CLI writers; all 36 `updater_checks.py` rollout/relaunch/check-in tests pass together).
  - *Open*: None.

## Remaining work

None. Ready for coordinator publish.

## Commits and gates

- **Branch**: `feat/docket-2ht.6-checkins` (worktree `~/dev/utils/docket-checkinsbuild`, not pushed)
- **Integration tip merged**: `67668606b50646939b06fc6cc4eb2d8d0122e616`
- **Passing HEAD**: `a7305dd3a2c0e48e466dff8647f614f135444bf1`
- **Merge commits since `report-r2.md`**:
  - `2707afb2` `Merge remote-tracking branch 'origin/feat/docket-dnc.37.3-split-desk' into feat/docket-2ht.6-checkins` (`c3af265c`, resolving `view.rs`, `lib.rs`, `updater_schedule.py`)
  - `a7305dd3` `Merge remote-tracking branch 'origin/feat/docket-dnc.37.3-split-desk' into feat/docket-2ht.6-checkins` (`67668606`)
- **Recorded gate command** (run under `flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock` from `~/dev/utils/docket`):
  1. `python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-2ht.6 --gate "nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh"` — exit 0
- **Gate output**:
  - `check_gate docket-2ht.6: ok`
  - `gates feat/docket-2ht.6-checkins: ok`
  - Recorded in `~/dev/utils/docket/builds/docket-2ht.6/gates.json` for base `67668606b50646939b06fc6cc4eb2d8d0122e616` and tip `a7305dd3a2c0e48e466dff8647f614f135444bf1` (`exit: 0`, `2026-12-18T15:51:49.411425+00:00`).
- **Child terminals started**: none. **Scratch windows left open**: none.
