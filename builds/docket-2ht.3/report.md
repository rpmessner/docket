# Report: docket-2ht.3

Branch `feat/docket-2ht.3-update-schedule` from `0637515624daacc97c6b4b5fc60be49021782ebe`.
Passing HEAD: `f5701d31fad4b1bbf11784c76c7f53b5a7e50827` (full gate recorded at `459873a800ff9b77b07d08d8edd6a8db98ba3c24`; coordinator requested focused checks only on the LaunchAgent rename).
Commits:
- `93e04027` — `feat(docket-2ht.3): add updater schedule state machine and CLI policy export`
- `459873a8` — `feat(docket-2ht.3): add user-level OS schedules and verified Herdr receipt poller`
- `f5701d31` — `fix(docket-2ht.3): rename LaunchAgent to org.docketapp.docket-updater`

No child terminals, scratch windows, real OS jobs, or live Herdr calls to other machines were started.

## What changed

- **Schedule & receipt-check state machine (`crates/docket-core/src/updater_schedule.rs`, `crates/docket-cli/src/output.rs`, `crates/docket-cli/src/main.rs`)**:
  - Added a `docket_fsm::machine!` table beside `docket_core::updater` covering `Unscheduled`, `Scheduled`, `Reading`, `Offline`, and `Incompatible` across triggers (`Login`, `Wake`, `Reconnect`, `Timer`), grant lifecycle (`Register`, `TokenChanged`, `Revoke`), and receipt outcomes (`Unreachable`, `Malformed`, `Replayed`, `Incompatible`, `Current`, `Newer`).
  - Only `Reading + Current | Newer` emits `HandOff`. `Reading + Incompatible` emits `ReportIncompatible` and never hands off to activation. `Revoke` from any state transitions to `Unscheduled` with `WithdrawJob`.
  - Exported the legal transition table via `docket updater schedule-table --json` (version 1) and extracted `updater_command()` in `docket-cli/src/main.rs` to keep `run()` within Clippy's line limit.
- **Desktop pinning & enrollment-bound OS schedules (`scripts/enrollment.py`, `scripts/bootstrap`, `scripts/schedule_os.py`, `scripts/removal.py`)**:
  - `enrollment.py` adds `valid_desktop()`, `registration(root)`, and optional pinned `desktop: {name, id}` alongside `source: "github.com/rpmessner/docket"`. `grant(root)` continues returning the enrollment token.
  - `bootstrap --enroll` supports `--desktop NAME` (resolving Herdr machine `id` via `hc machine ls --json` or explicit `--desktop-id`) and installs the user-level OS schedule only after `grant(root)` is present. `--revoke`, `--remove`, and `--check` without a grant withdraw the managed OS job.
  - `schedule_os.py` manages user-level jobs without root:
    - Linux: systemd user units in `$XDG_CONFIG_HOME/systemd/user/` (`docket-updater.service`, 5-minute `docket-updater.timer`, `docket-updater-login.service`, and `docket-updater-watch.service` for logind `PrepareForSleep` wake and `ip monitor` reconnect).
    - macOS: LaunchAgent at `~/Library/LaunchAgents/org.docketapp.docket-updater.plist` (`Label: "org.docketapp.docket-updater"`, `RunAtLoad: true`, `StartInterval: 300`, `WatchPaths: ["/Library/Preferences/SystemConfiguration"]`, `LimitLoadToSessionType: "Aqua"`, `ProcessType: "Background"`).
    - Idempotent reinstall avoids bouncing a running timer/LaunchAgent when unit files are unchanged. Live `systemctl`/`launchctl` commands are never invoked when `HOME` is a scratch directory unless a test supplies an explicit runner.
  - `removal.py` includes `receipt-state.json`, `schedule-status.json`, and schedule log files in `preview(root)`.
- **Receipt poller & history verification (`scripts/updater_schedule.py`)**:
  - `SchedulePoller` executes the exported Rust schedule table, withdraws OS jobs when `enrollment.grant(update_root())` is absent, and constructs a fresh `Updater` worker per enrollment token.
  - `read_desktop_receipt()` verifies both pinned desktop `name` and `id` in `hc machine ls --json` (rejecting retargeted aliases before calling `hc exec`), then reads `hc exec --on <name> --json --timeout 15 -- docket install-receipt --json`.
  - `parse_receipt()` checks `version` first so unknown versions (e.g. `version: 2`, even with new fields) raise `IncompatibleUpdater`, stop activation, and report `"incompatible updater"`. Exact key check (`version`, `generation`, `source_sha`) rejects malformed payloads and any injected commands, URLs, or paths.
  - `verify_integration_history()` verifies `source_sha` is a commit ancestor of the locally pinned official source's trusted published integration refs (`git merge-base --is-ancestor`).
  - `save_high_water()` / `classify_target()` reject older, replayed, and conflicting receipts while allowing a deliberate desktop rollback published at a newer generation. Offline/unreachable polls keep the last working version quietly and converge directly on the latest receipt on reconnect.
  - `HeadlessWindow` checks the docket window lock without ever relaunching an open window.

## Evidence

- `crates/docket-core/tests/updater_schedule.rs`: exhaustive 65-pair matrix check against `fixtures/updater_schedule.matrix` and `fixtures/updater_schedule.mmd`, reachability of all 5 states, and `HandOff` / `ReportIncompatible` / `WithdrawJob` invariants.
- `scripts/test_enrollment.py` (15 tests passing): desktop pinning via `--desktop-id` and fake `hc`, Linux systemd unit and macOS LaunchAgent generation, refusal without grant, idempotent reinstall, withdrawal on `--revoke`, and preservation of unmanaged units.
- `scripts/updater_checks.py` (26 tests passing via `cargo test -p docket-cli --test updater`):
  - `Login`, `Wake`, `Reconnect`, `Timer` triggers, same-receipt no-op, closed-window on-disk activation, and open-window `Ready` without relaunch.
  - Older, replayed, conflicting receipts rejected; deliberate rollback at a new generation accepted.
  - Malformed receipts and injected `url`/`command`/`path` fields rejected.
  - Unknown receipt version (`version: 2`, both initially and mid-build before swap) stops activation and reports `"incompatible updater"`.
  - Unmerged branch SHA rejected by published integration history check; retargeted desktop alias rejected before `hc exec`.
  - Offline catch-up across two desktop installs (gen 1 → offline during gen 2 & 3 → reconnect) converges directly on gen 3 without building gen 2.
  - Grant absence withdraws OS job; revoke + re-enroll creates a fresh `Updater` worker bound to the new token.
  - Headless CLI entrypoint (`updater_schedule.py --trigger timer`) exits 0 on update, exits 0 silently when offline, and exits 2 with `"incompatible updater"` on unknown receipt version.

## Review findings

- **Standards**:
  - Fixed: `docket-cli/src/main.rs::run` hit `clippy::too_many_lines` (104/100); extracted `updater_command()` helper.
  - Fixed: removed unused `parse_receipt` import in `scripts/updater_checks.py` and set executable mode on `scripts/updater_schedule.py`.
  - Open: none.
- **Spec**:
  - Verified all requirements in `docket-2ht.3` and `docs/specs/bootstrap.md` decisions 5–7 (triggers, Herdr route, desktop + official source pinning, monotonic generation, published integration history, no receipt commands/URLs/paths, unknown format stops activation, offline catch-up, no window relaunch, enrollment-gated OS jobs, fresh worker per token).
  - Open: none.
- **Risk**:
  - Fixed: `save_high_water()` now runs under `consent_lock(root)` and re-checks the current high-water mark so concurrent triggers cannot regress `receipt-state.json`.
  - Fixed: systemd `ExecStart=` quoting in `schedule_os.py` switched from POSIX single-quoting to systemd double-quoting for paths with spaces.
  - Fixed: `schedule_os.install()` skips rewriting and `launchctl bootout`/`systemctl` reloads when unit files already match, preventing a running LaunchAgent from terminating itself on sync.
  - Open: live `launchctl` / `systemctl --user` execution and real Herdr route polling are verified only via fakes/scratch homes here; real-machine verification belongs to the owner on `work_mac` / `my_mac`.

## What the owner would try on `work_mac` later

Subject to work policy, in a disposable `HOME` (or after reviewing enrollment for a real paired install):
1. Enroll with the desktop pinned: `./scripts/bootstrap --enroll --desktop <desktop-alias>` (confirm `~/Library/LaunchAgents/org.docketapp.docket-updater.plist` is created with `Label: org.docketapp.docket-updater`, `RunAtLoad`, `StartInterval: 300`, and `WatchPaths`, and `enrollment.json` pins the desktop's Herdr `id`).
2. With no Docket window running, publish a new desktop install receipt (`docket install-receipt publish <sha>`) and trigger a poll (`scripts/updater_schedule.py --trigger timer --source <local-mirror>`); confirm the viewer activates on disk without opening a window.
3. Open Docket, publish another desktop receipt, and confirm the poller stages the update to `Ready` without relaunching the running window.
4. Disconnect from the desktop LAN while two desktop installs publish, reconnect, and confirm the viewer catches up directly to the latest generation without building the skipped one.
5. Run `./scripts/bootstrap --revoke` and confirm `org.docketapp.docket-updater.plist` is unloaded and removed.

## Remaining work

None for `docket-2ht.3`.

## Final gate

Command recorded via `closeout.py gate`:
```sh
(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-2ht.3 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh')
```
- Full gate recorded at `459873a800ff9b77b07d08d8edd6a8db98ba3c24`: `check_gate docket-2ht.3: ok` / `gates feat/docket-2ht.3-update-schedule: ok` (exit 0; `cargo fmt`, `cargo clippy` with `CARGO_BUILD_WARNINGS=deny`, `cargo test --workspace --locked` including 672 window tests and 26 updater checks, `cargo deny`, `lint_floor.py` 68 entries / 6 crates, `guard-text.sh` 1127 tests / 0 expectations, 15 scripts tests, 29 mac tests).
- Focused checks on new HEAD `f5701d31fad4b1bbf11784c76c7f53b5a7e50827` (per coordinator instruction, no full gate rerun):
  - `cargo test -p docket-cli --no-default-features --locked --test updater`: 26 tests OK (`test tests::local_rollout ... ok`)
  - `PYTHONPATH=scripts python3 -B -m unittest scripts/test_enrollment.py`: 5 tests OK
