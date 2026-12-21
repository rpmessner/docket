# Report: docket-iim (build round)

Captured: 20a275bb2f500a0759ac8e7eacf4417d186e349e cf6f61d26408cbb7d34194220bc87befbfa052b7

Built `docket-iim` to the owner's approved **Pill** design (`docket-q-69f974f4bcdadfaa`, `156a8806...`) with click-only relaunch (`docket-q-64921f1ae64ea5c5`) on branch `feat/docket-iim-update-pill` in `~/dev/utils/docket-updatepill`.

## What changed

- `90de4000` **feat(updater): persist staged status and add click relaunch handoff**
  - `scripts/updater.py`: added `Updater.load_staged(name)` to rehydrate and re-verify a staged candidate across process invocations.
  - `scripts/updater_schedule.py`: persisted `candidate`, `generation`, `revision`, `ready_since` (preserved across repeat polls and transient offline checks), and `failure_stage` in `schedule-status.json`; added `SchedulePoller.relaunch()`, `InteractiveWindow`, and `--relaunch --wait-pid <pid>` CLI handoff (terminates old window, waits for window lock release, activates generation, launches replacement window, verifies `docket ui state` `source_sha`, and rolls back cleanly on failure).
  - `scripts/updater_checks.py`: added tests covering staged `ready_since` preservation (including across offline polls), build-failure refusal, and end-to-end CLI `--relaunch --wait-pid` handoff.
  - `crates/docket-platform/src/updater.rs`, `crates/docket-platform/src/lib.rs`: added `updater_dir()` and `run_updater_relaunch(pid)` (locates `updater_schedule.py` via override, checkout ancestry, or managed systemd/LaunchAgent unit and spawns `--relaunch --wait-pid` in its own process group).
- `22e9044e` **feat(window): add machine-bar update pill and relaunch session restore**
  - `crates/docket-window/src/update.rs`: declared the 7-state × 7-event `docket_fsm::machine!` (`None`, `Fresh`, `Aged`, `Urgent`, `Saving`, `Relaunching`, `Failed`), validated `schedule-status.json` + candidate `receipt.json` revision, computed age tiers (`<2d` Fresh, `2–6d` Aged, `7d+` Urgent), and wired click/poll/saving transitions (never relaunching from `None`/`Saving`/`Relaunching`/`Failed`, restoring exact Ready tier after a write finishes without auto-relaunching).
  - `crates/docket-window/src/update/view.rs`, `crates/docket-window/src/view/picker/shortcuts.rs`: rendered the machine-bar pill beside Local (both Local and far machine views), matching the approved Pill visuals, reserving pill width in `project_room` and `wrap_bar`, with `FocusHandle` + `kit::ring` keyboard focus and Enter/Space activation for clickable states only.
  - `crates/docket-window/src/update/session.rs`, `crates/docket-window/src/lib.rs`, `crates/docket-window/src/machines.rs`, `crates/docket-window/src/questions.rs`, `crates/docket-window/src/steps.rs`, `crates/docket-window/src/view.rs`, `crates/docket-window/src/shot.rs`: saved/restored active machine, project, all-projects, screen/decision tab, ticket, question, and local drafts via atomic `0600` `relaunch-session.json` (alongside existing `save_machine` and `machines.answers` persistence), cleaned up session file on relaunch error, populated `source_sha` on far-machine `WindowState` so relaunch verification works while viewing a far machine, and preserved pill state in `Shell::shot_with`.
  - `crates/docket-window/src/input_tests/update_pill.rs`: added real-render GPUI input tests for all states, click/keyboard activation, saving-then-ready without auto-relaunch, failed refusal, crowded machine bars, far machine views, `Request::Shot` rendering, and cross-relaunch draft/selection restore.
- `aaa46808`, `3484dc3a`, `cf6f61d2` **Merge remote-tracking branch `origin/feat/docket-dnc.37.3-split-desk` into `feat/docket-iim-update-pill`** (synced through current integration tip `20a275bb2f500a0759ac8e7eacf4417d186e349e`, resolving the `lib.rs` poll conflict by preserving both `claimed.observe` and `update::read_observed`).

## Evidence

- Captures: `~/dev/utils/docket/builds/docket-iim/evidence/` with `manifest.json` containing all 7 distinct Before/After pairs captured via `Request::Shot` (`fresh`, `aged-wide`, `fresh-narrow`, `aged`, `relaunching`, `failed`, `saving`) on the fictional rail fixture at `658×810` and `1198×810`, dark and light.
  - Visually inspected all 7 `after-*.png` renders: quiet green outline on `fresh` and `fresh-narrow`, solid amber 5-day pill on `aged-wide` and `aged` (fits single line at 658px without moving Projects), plain accent `Relaunching…`, red `Update build failed · Retrying` with no button affordance, and accent `Can’t relaunch · Saving draft…`.
- Tests:
  - `crates/docket-window/src/update.rs`: 4 unit tests (49-pair exhaustive `TABLE`, reachability of all 7 states, `mermaid()`, refusal invariants, age tiers/labels, receipt revision validation).
  - `crates/docket-window/src/input_tests/update_pill.rs`: 6 real-render GPUI tests covering all states, mouse click, Tab + Enter activation, saving deferral + no auto-relaunch, failed refusal, crowded machine bars, far-machine `source_sha`, session + multi-repo draft restore, and all 7 evidence shots.
  - `crates/docket-platform/src/updater.rs`: systemd `ExecStart` quoting test + `boundary.rs` platform isolation check.
  - `scripts/updater_checks.py` (35 tests via `cargo test -p docket-cli --test updater`): staged `ready_since` preservation across repeat and offline polls, failed build refusal, and full CLI `--relaunch --wait-pid` close/swap/relaunch/verify handoff.

## Review notes

Reviewed diff against `f6b8c4e641655e3f460219efac7112562e2883a9` (and post-merge against `20a275bb2f500a0759ac8e7eacf4417d186e349e`) in session across Standards, Spec, and Risk:

- **Standards**:
  - *Fixed*: Moved OS-specific schedule lookup and `process_group(0)` spawn out of `docket-window` into `docket-platform/src/updater.rs` (caught by `platform_names_stay_in_platform`).
  - *Fixed*: Stepped `SchedulePoller.relaunch()` through `self.worker.step(...)` on missing candidate instead of assigning `self.worker.state = 'Retry'` directly.
  - *Fixed*: Deduplicated draft collection/restoration loops in `update/session.rs` and removed `Result::ok` / `fs::write` / `too_many_lines` lints.
  - *Open*: None.
- **Spec**:
  - *Fixed*: Added `FocusHandle` + `track_focus` + `kit::ring` so Tab + Enter/Space actually activates the pill; wired `UpdatePill::snapshot()` into `Shell::shot_with` so `Request::Shot` renders the pill; added `source_sha` to far-machine `Machines::state` so relaunch confirmation succeeds on far-machine views.
  - *Open*: None.
- **Risk**:
  - *Safety fact*: A click cannot lose drafts or relaunch into a broken build because `UpdatePill` refuses `Click` outside Ready states, `click_update_pill` gates on `update_write_in_flight()` (questions, steps, far decisions) and atomically writes `0600` `relaunch-session.json` before handoff, and `SchedulePoller.relaunch()` re-verifies enrollment, candidate receipt, inventory, and binary identity before closing the window or swapping `current`. Proven by `input_tests::update_pill` and `scripts/updater_checks.py`.
  - *Fixed*: Preserved verified staged `ready` status and `ready_since` across transient `offline` polls in `SchedulePoller._write_status()` so disconnecting does not hide the pill or reset its age counter; cleared `relaunch-session.json` if handoff fails while the old window stays open.
  - *Open*: None.

## Final gate

- Passing HEAD: `cf6f61d26408cbb7d34194220bc87befbfa052b7`
- Command recorded via `closeout.py gate docket-iim` (under `flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock`):
  - `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`
- Result: `check_gate docket-iim: ok`, `gates feat/docket-iim-update-pill: ok` (exit 0; recorded in `builds/docket-iim/gates.json`).
- Main checkout `docket check`: `tickets valid`.

## Not verified / Remaining work

- Live macOS install/relaunch (`Docket.app` via `/usr/bin/open -n`) on `work_mac` is out of scope for this build and left for the coordinator's Mac verification.
- No child terminals or live scratch windows were started during this session.

## Try it

None (`## Browser checks` is None; native GPUI desktop window verified via headless `Request::Shot` captures and GPUI input tests).
