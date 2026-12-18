# Report: docket-2ht.6 (Implementation — Footer popover)

Captured: 20a275bb2f500a0759ac8e7eacf4417d186e349e 13a5cedd4fe8d42b6b27f51b915d9c78ad3fbea3

## What changed

Implemented enrolled machine update check-ins end to end for the owner's picked **Footer popover** design (`docket-q-63594fd8262ea255`, `builds/docket-2ht.6/design-pack.md`, `docs/specs/bootstrap.md` decisions 5–7):

- **Core check-in reconciliation and private desktop registry (`crates/docket-core/src/checkins.rs`, `crates/docket-platform/src/lib.rs`)**:
  - Declared the check-in reconciliation state machine with `docket_fsm::machine!` (`NoneEnrolled`, `Updating`, `Failed`, `Current`, `Stale` × 8 events = 40 exhaustive pairs), tested over `TABLE`.
  - Validated versioned (`version: 1`) sanitized check-in payloads with `#[serde(deny_unknown_fields)]`: bounded alias, 32-hex derived `enrollment_id`, bounded `attempt_id`, positive `generation`, 40-hex non-zero `target_sha`/`running_sha`, RFC3339 UTC `observed_at`, `window_open`, bounded `Stage` (`current`, `building`, `ready`, `failed`), and bounded `ErrorCode` (`check`, `build`, `verify`, `activate`, `relaunch`, `rollback`, `waiting_fork`, `waiting_hook`, `incompatible`).
  - Enforced `(enrollment_id, attempt_id)` deduplication (bounded 64-entry history), monotonic success generation guard (a delayed failure at `gen <= accepted_success_generation` never replaces `Current`, recording `ignored_late_failure` instead), and missed-check-in staleness evaluation (`now - observed_at > 15m` transitions to `Stale`, never `Current`).
  - Stored the private desktop registry atomically at `<data_dir>/checkins.json` (`0600`) under an exclusive lock on `<data_dir>/checkins.lock` (`0600`) via new `docket_platform::open_private_lock` and `docket_platform::write_private_atomic` helpers, rejecting symlinks and corruption.
- **Desktop CLI ingest and listing (`crates/docket-cli/src/checkins.rs`, `crates/docket-cli/src/main.rs`, `crates/docket-cli/src/output.rs`)**:
  - Added `docket updater check-in --json` (reads bounded ≤16 KiB JSON from stdin, reconciles into `<data_dir>/checkins.json`, returns structured JSON ack).
  - Added `docket updater check-ins --json` (lists enrolled machines with live staleness evaluation and optional desktop `install-receipt.json` metadata).
  - Added `docket updater check-in-table --json` (exports the check-in FSM transition table).
- **Viewer outbound reporting and pending-failure queue (`scripts/updater_checkins.py`, `scripts/updater_schedule.py`, `scripts/enrollment.py`)**:
  - Derived `enrollment_id` via `sha256("checkin:" + token)[:32]` so raw local consent tokens never leave the viewer.
  - Added `PendingReports` persisting unsent failure reports locally in `<updater_root>/pending-reports.json` (`0600`, bounded to 32 entries, symlink/permission checked) and flushing queued reports on reconnect even after recovery.
  - Added `send_desktop_checkin` verifying pinned desktop `(name, id)` via `hc machine ls --json` and delivering sanitized JSON over `hc exec --on <desktop> -- docket updater check-in --json` stdin.
  - Integrated check-in reporting (including rollback failures) into `SchedulePoller` and optional backward-compatible `alias` into `enrollment.py`.
- **Desktop window Footer popover (`crates/docket-window/src/checkins.rs`, `model.rs`, `view.rs`, `builds.rs`, `lib.rs`, `shot.rs`)**:
  - Added `Check-ins: N <worst state>` footer button beside `Build limit` (separated by a 1px vertical divider; compact summary at `570..759px`, icon-only when `< 570px` or when a coordinator warning crowds `< 1060px`; hidden on far-machine tabs and `< 360px` ultra-narrow stress widths).
  - Worst-state priority (`Failed` > `Stale` > `Updating` > `Current` > `0 enrolled`) mapped strictly to `theme.rs` roles (`Red`, `Orange`, `Yellow`, `Green`, `Muted`).
  - Upward `kit::menu_panel` popover listing enrolled machines (status pill, running/target short SHAs, generation, check-in age, window open/closed, bounded detail/error copy, delayed-failure audit note, and desktop receipt header), capped at `max_h(320px)` with scroll for >5 machines, with no retry or relaunch buttons.
  - Declared panel toggle FSM (`Closed`/`Open` × `Toggle`/`Close`/`Dismiss`) with mutual exclusion against `limit_controls`, keyboard Tab/Enter support, `Escape` dismissal with trigger focus restoration, outside-click dismissal, live `<data_dir>` file watching + 3s relative-age refresh, and non-blocking `"Could not read machine check-ins."` error state (never claiming `0 enrolled` or blocking ticket reads).

## Evidence

- **Captured**: `Captured: 20a275bb2f500a0759ac8e7eacf4417d186e349e 13a5cedd4fe8d42b6b27f51b915d9c78ad3fbea3`
- **Manifest**: `~/dev/utils/docket/builds/docket-2ht.6/evidence/manifest.json`
- **Captures directory**: `~/dev/utils/docket/builds/docket-2ht.6/evidence/` (14 PNGs via `Request::Shot`, made-up data for `cedar-mac` and `birch-mac`, 1x scale, visually inspected)

| Change | Viewport / Theme | Before (`20a275bb`) | After (`13a5cedd`) |
| --- | --- | --- | --- |
| `docket-2ht.6/all-current` | 1198×810 Dark | `all-current-before.png` | `all-current-after.png` |
| `docket-2ht.6/updating` | 658×810 Light | `updating-before.png` | `updating-after.png` |
| `docket-2ht.6/failed` | 1198×810 Dark | `failed-before.png` | `failed-after.png` |
| `docket-2ht.6/delayed-failure` | 1198×810 Light | `delayed-failure-before.png` | `delayed-failure-after.png` |
| `docket-2ht.6/missed-checkin` | 658×810 Dark | `missed-checkin-before.png` | `missed-checkin-after.png` |
| `docket-2ht.6/none-enrolled` | 658×810 Light | `none-enrolled-before.png` | `none-enrolled-after.png` |
| `docket-2ht.6/closed-failed` | 658×810 Dark | `closed-failed-before.png` | `closed-failed-after.png` |

- **Automated tests added (TDD, red → green)**:
  - `crates/docket-core/tests/checkins.rs` (9 tests): exhaustive 40-pair FSM check, delayed failure after newer success, heartbeat + next-gen note clearing, stale-generation non-regression, `(enrollment_id, attempt_id)` dedupe + 64-entry cap, staleness timeout + copy, failure/building/ready copy, malformed payload rejection, `0600` atomic persistence + symlink/corruption rejection, install receipt reader.
  - `crates/docket-cli/tests/checkins.rs` (4 tests): CLI ingest/dedupe/delayed-failure/stale listing, malformed/unknown/oversized rejection, FSM table export, 6-process concurrent check-in stress test.
  - `scripts/test_checkins.py` (4 tests) and `scripts/updater_checks.py` (`CheckinFlow`, 33 total updater checks): derived `enrollment_id`, sanitized payload validation, `0600` `pending-reports.json` persistence + post-recovery flush, pinned desktop Herdr exec delivery, and end-to-end `SchedulePoller` → compiled `docket updater check-in --json` delayed-failure flow.
  - `crates/docket-window/src/checkins.rs`, `model.rs`, `input_tests/checkins.rs` (7 tests): panel FSM table, real hitbox click toggle, keyboard Enter + Escape focus restoration, outside-click dismissal, mutual exclusion with `limit_controls`, unreadable registry non-blocking error state, >5 machine scroll cap (`<= 320px`), narrow 658px layout check, and `Request::Shot` capture harness.

## Review findings

Reviewed diff against `f6b8c4e641655e3f460219efac7112562e2883a9` sequentially across all three axes:

- **Standards**:
  - *Fixed (Important)*: Moved Unix `0600` lock/atomic file primitives (`open_private_lock`, `write_private_atomic`) from `docket-core` into `docket-platform` to satisfy `platform_names_stay_in_platform` boundary test.
  - *Fixed (Important)*: Replaced direct `self.state = State::Closed` / `State::Open` writes in `crates/docket-window/src/checkins.rs` with explicit `Event::Dismiss` transitions through `step()`.
  - *Fixed (Important)*: Added explicit `Event::StaleGeneration` and `Effect::RecordSeen` to `crates/docket-core/src/checkins.rs` so `apply()` has no side-channel outcome branching inside its effect loop.
  - *Fixed (Minor)*: Extracted `Shell::prepare_local` and `popover_header` to stay under `clippy::too_many_lines` with zero `#[expect]` attributes (text guard baseline remains 0 expectations).
  - *Open*: None.
  - *Declined to judge*: Deduplicating `InstallReceipt::read` inside pre-existing `crates/docket-cli/src/install_receipt.rs` — left untouched as outside `docket-2ht.6` scope.
- **Spec (`docket-2ht.6`, `docket-q-63594fd8262ea255`, `design-pack.md`, `docs/specs/bootstrap.md` decisions 5–7)**:
  - *Fixed (Important)*: Adjusted footer crowding behavior (`icon_only` when a coordinator warning crowds `< 1060px`) so urgent coordinator warnings (`input_tests::wake::catch_up_once` and `start_live_session`) never truncate while keeping 658px and 1198px Check-ins triggers exact to the picked pictures.
  - *Fixed (Minor)*: Reported `rollback` failure check-ins in `SchedulePoller` before re-raising `RollbackFailed`.
  - *Open*: None. All 7 picked states, copy strings, theme color roles, monotonic success preservation, staleness marking, and absence of retry/relaunch buttons match the approved design.
  - *Declined to judge*: Live Mac-side Herdr reporting against real hardware — tested with made-up data and mock `hc` fixtures only, per brief.
- **Risk**:
  - *Load-bearing safety fact*: Every write to `<data_dir>/checkins.json` acquires an exclusive lock on `<data_dir>/checkins.lock` before reading, reconciles in memory, and atomically replaces `<data_dir>/checkins.json` via a `0600` tempfile + `fsync` + `rename` + directory `fsync` (`crates/docket-core/src/checkins.rs`, `crates/docket-platform/src/lib.rs`).
  - *Proof (Level 4)*: `crates/docket-cli/tests/checkins.rs::concurrent_checkins_preserve_every_machine_without_corruption` spawns 6 concurrent `docket updater check-in --json` processes writing distinct machines to the same `XDG_DATA_HOME` and verifies all 6 survive intact (`passed` in gate).
  - *Cleared risks*: Existing v1 `enrollment.json` files without `alias` remain valid (`scripts/test_enrollment.py` and `updater_checks.py` pass); corrupted/symlinked `checkins.json` never blocks ticket reads or claims `0 enrolled` (`model::tests::corrupt_checkins_adds_notice_without_claiming_empty`); far-machine tabs omit desktop check-ins controls; CLI help surface (`fixtures/help.txt`) and `--no-default-features` dependency boundary are unchanged.
  - *Open*: None.

## Remaining work

None. Ready for coordinator close-out and publication.

## Commits and gates

- **Branch**: `feat/docket-2ht.6-checkins` (worktree `~/dev/utils/docket-checkinsbuild`)
- **Integration tip merged**: `20a275bb2f500a0759ac8e7eacf4417d186e349e`
- **Passing HEAD**: `13a5cedd4fe8d42b6b27f51b915d9c78ad3fbea3`
- **Commits**:
  - `450d8c75` `feat(docket-2ht.6): add core check-in reconciliation FSM and private registry`
  - `aad78850` `feat(docket-2ht.6): add updater check-in CLI ingest and listing commands`
  - `50161f96` `feat(docket-2ht.6): add viewer check-in reporter and pending failure queue`
  - `a7f7aa4e` `feat(docket-2ht.6): add desktop check-ins footer popover and input tests`
  - `31593c58` `refactor(docket-2ht.6): route all check-in panel transitions through FSM and prove concurrent lock safety`
  - `beacb064` `Merge remote-tracking branch 'origin/feat/docket-dnc.37.3-split-desk' into feat/docket-2ht.6-checkins`
  - `d6bf2ddf` `test(docket-2ht.6): emit flat evidence capture filenames`
  - `cb9b7007` `Merge remote-tracking branch 'origin/feat/docket-dnc.37.3-split-desk' into feat/docket-2ht.6-checkins`
  - `a4b09f50` `style(docket-2ht.6): format checkins CLI stdin bound`
  - `13a5cedd` `fix(docket-2ht.6): use compact check-ins trigger when a coordinator warning crowds the footer`
- **Recorded gate command** (run under `flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock` from `~/dev/utils/docket`):
  1. `python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-2ht.6 --gate "nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh"` — exit 0
- **Gate output**:
  - `check_gate docket-2ht.6: ok`
  - `gates feat/docket-2ht.6-checkins: ok`
  - Recorded in `~/dev/utils/docket/builds/docket-2ht.6/gates.json` for tip `13a5cedd4fe8d42b6b27f51b915d9c78ad3fbea3` (`exit: 0`, `2026-12-18T04:07:27.925437+00:00`).
- **Main checkout `docket check`**: `valid: true`, `errors: []` (only pre-existing unrelated ticket warnings).
- **Child terminals started**: none. **Scratch windows left open**: none.
