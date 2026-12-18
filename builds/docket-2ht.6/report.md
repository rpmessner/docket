# Report: docket-2ht.6 (Design round — mockups only)

## What changed

- Produced whole-window Rail kit mockups (16 local PNGs, ≤ 16 cap) via `Request::Shot` at `658×810` and `1198×810` in Dark and Light themes, comparing **Today**, **Option A (`Footer popover`)**, and **Option B (`Top drawer`)** across all six required states (`all-current`, `updating`, `failed`, `delayed-failure`, `missed-checkin`, `none-enrolled`) plus the ambient closed failure trigger (`closed-failed`).
- Wrote the design pack at `~/dev/utils/docket/builds/docket-2ht.6/design-pack.md` covering Data (current receipt/enrollment/receipt-state schema at `f6b8c4e6` + proposed private `checkins.json` registry and `pending-reports.json` queue), State (current `docket_core::updater` + proposed check-in reconciliation machine with monotonic generation guard and staleness timeout), Flows (normal rollout + delayed failure after success, build failure + missed check-in), UI states/copy (`ui-patterns`), and rendered visual critique (`ux-critique`).
- Committed the throwaway `#[cfg(test)]`-gated mockup harness on `design/docket-2ht.6` (`f2206cf0ff6e2ec4fba1b20b57347d52f3e464c3`). No product code is kept from this round; discard this branch after the owner picks an option. No Try it.
- Coordinator published the mockup images to `pr-assets` at `5f8509e93a2799dbfbef1c541c62179c3ed5d6a1`.

## Options and recommendation

- **Today (`current` / `today`)**:
  - Desktop window has no view of enrolled machine update check-ins in either wide (`1198×810` Dark) or narrow (`658×810` Light) layouts.
- **Option A — Footer popover (`footer-popover`) — Recommended**:
  - Adds a compact menu-style trigger in the desktop footer beside build capacity (`Check-ins: 2 current`, `Check-ins: 1 failed`, `Check-ins: 1 stale`, `Check-ins: 2 updating`, or `Check-ins: 0 enrolled`; drops the `Check-ins:` prefix on narrow windows), separated from `1 running · Build limit: 3` by a 1px vertical divider.
  - Clicking opens an upward `kit::menu_panel` popover aligned above its trigger, listing each enrolled machine with alias, status pill, running → target revision and generation, last check-in age, window open/closed state, and bounded stage/error or late-failure note.
  - **Why Option A**: Keeps desktop-wide operational telemetry grouped in the footer alongside `Build limit` (using the same upward popover pattern as `limit_controls`), causes zero layout shift on the ticket board when opened, and avoids crowding the top machine bar alongside `Local`, connected far machines, `+`, and `docket-iim`'s picked update Pill.
- **Option B — Top drawer (`top-drawer`) — Alternative**:
  - Adds a compact summary chip next to `Local` in the top machine bar (`2 current`, `1 failed`, `1 stale`, `2 updating`, `0 enrolled`).
  - Clicking expands an inline framed drawer directly below the header (matching `+` / `machine_form`), rendering a single-line aligned table at `1198px` and stacked rows at `658px`.
  - **Trade-off**: Never covers any ticket or decision card while open and makes scanning many machines easy at wide widths, but shifts the entire board down by 110–190px when toggled and competes for tight horizontal space in the top machine bar at `658px`.

Both options map status colors strictly to Docket's `theme.rs` role table (`Green` = Current / Ready to relaunch, `Yellow` = Building, `Orange` = Stale / missed check-in, `Red` = Failed, `Muted` = 0 enrolled), preserve `Current` when a delayed failure arrives after a newer generation succeeded, mark missed check-ins `Stale` (never `Current`), and offer no fake retry/relaunch buttons inside the desktop view.

## Evidence

- Local worktree image folder: `~/dev/utils/docket-checkins/.pi/design/docket-2ht.6` (16 PNGs, verified `658×810` and `1198×810`)
- Design pack: `~/dev/utils/docket/builds/docket-2ht.6/design-pack.md`
- Published `pr-assets` commit: `5f8509e93a2799dbfbef1c541c62179c3ed5d6a1`

### Option → change mapping

| Option | Local folder | Published `pr-assets` path | States / changes covered |
| --- | --- | --- | --- |
| Today | `today/` | `docket-2ht.6/all-current/current.png`, `docket-2ht.6/today/{wide-dark,narrow-light}.png` | `wide-dark` (1198 Dark, also copied to `all-current/current.png`), `narrow-light` (658 Light) |
| Option A: Footer popover (Recommended) | `footer-popover/` | `docket-2ht.6/<change>/footer-popover.png` | `all-current` (1198 Dark), `updating` (658 Light), `failed` (1198 Dark), `delayed-failure` (1198 Light), `missed-checkin` (658 Dark), `none-enrolled` (658 Light), `closed-failed` (658 Dark) |
| Option B: Top drawer | `top-drawer/` | `docket-2ht.6/<change>/top-drawer.png` | `all-current` (1198 Dark), `updating` (658 Light), `failed` (1198 Dark), `delayed-failure` (1198 Light), `missed-checkin` (658 Dark), `none-enrolled` (658 Light), `closed-failed` (658 Dark) |

### Pinned image URLs

Image: https://github.com/rpmessner/docket/blob/5f8509e93a2799dbfbef1c541c62179c3ed5d6a1/docket-2ht.6/all-current/current.png?raw=true
Image: https://github.com/rpmessner/docket/blob/5f8509e93a2799dbfbef1c541c62179c3ed5d6a1/docket-2ht.6/all-current/footer-popover.png?raw=true
Image: https://github.com/rpmessner/docket/blob/5f8509e93a2799dbfbef1c541c62179c3ed5d6a1/docket-2ht.6/all-current/top-drawer.png?raw=true
Image: https://github.com/rpmessner/docket/blob/5f8509e93a2799dbfbef1c541c62179c3ed5d6a1/docket-2ht.6/updating/footer-popover.png?raw=true
Image: https://github.com/rpmessner/docket/blob/5f8509e93a2799dbfbef1c541c62179c3ed5d6a1/docket-2ht.6/updating/top-drawer.png?raw=true
Image: https://github.com/rpmessner/docket/blob/5f8509e93a2799dbfbef1c541c62179c3ed5d6a1/docket-2ht.6/failed/footer-popover.png?raw=true
Image: https://github.com/rpmessner/docket/blob/5f8509e93a2799dbfbef1c541c62179c3ed5d6a1/docket-2ht.6/failed/top-drawer.png?raw=true
Image: https://github.com/rpmessner/docket/blob/5f8509e93a2799dbfbef1c541c62179c3ed5d6a1/docket-2ht.6/delayed-failure/footer-popover.png?raw=true
Image: https://github.com/rpmessner/docket/blob/5f8509e93a2799dbfbef1c541c62179c3ed5d6a1/docket-2ht.6/delayed-failure/top-drawer.png?raw=true
Image: https://github.com/rpmessner/docket/blob/5f8509e93a2799dbfbef1c541c62179c3ed5d6a1/docket-2ht.6/missed-checkin/footer-popover.png?raw=true
Image: https://github.com/rpmessner/docket/blob/5f8509e93a2799dbfbef1c541c62179c3ed5d6a1/docket-2ht.6/missed-checkin/top-drawer.png?raw=true
Image: https://github.com/rpmessner/docket/blob/5f8509e93a2799dbfbef1c541c62179c3ed5d6a1/docket-2ht.6/none-enrolled/footer-popover.png?raw=true
Image: https://github.com/rpmessner/docket/blob/5f8509e93a2799dbfbef1c541c62179c3ed5d6a1/docket-2ht.6/none-enrolled/top-drawer.png?raw=true
Image: https://github.com/rpmessner/docket/blob/5f8509e93a2799dbfbef1c541c62179c3ed5d6a1/docket-2ht.6/closed-failed/footer-popover.png?raw=true
Image: https://github.com/rpmessner/docket/blob/5f8509e93a2799dbfbef1c541c62179c3ed5d6a1/docket-2ht.6/closed-failed/top-drawer.png?raw=true
Image: https://github.com/rpmessner/docket/blob/5f8509e93a2799dbfbef1c541c62179c3ed5d6a1/docket-2ht.6/today/wide-dark.png?raw=true
Image: https://github.com/rpmessner/docket/blob/5f8509e93a2799dbfbef1c541c62179c3ed5d6a1/docket-2ht.6/today/narrow-light.png?raw=true

## Review notes (against `f6b8c4e641655e3f460219efac7112562e2883a9`)

- **Standards**:
  - *Fixed (Important)*:
    - Removed `#[ignore]` from `input_tests::checkins::checkins_pictures` (which violated `scripts/guard-text.sh`); when `CHECKINS_OUT` is unset it renders into a `tempfile::tempdir()` instead of mutating `.pi/design/`.
    - Fixed `clippy::too_many_lines` on `Shell::render` (`crates/docket-window/src/view.rs`) via `top_panels` / `bottom_panels` without adding any `#[expect]` attributes (keeping text-guard expectations at baseline 0).
    - Fixed `clippy::wildcard_enum_match_arm` and duplicated detail-ink logic in `crates/docket-window/src/checkins_mockup.rs` by extracting `detail_ink()`.
    - Fixed `clippy::too_many_lines` and `clippy::used_underscore_binding` in `crates/docket-window/src/input_tests/checkins.rs`, removed narration comments, and deleted the leftover duplicated `mod captures` in `checkins_mockup.rs`.
  - *Open*: None.
  - *Declined to judge*: `docket_fsm::machine!` reconciliation implementation — deferred to the implementation round because this branch is static `#[cfg(test)]` mockups only (proposed machine documented in `design-pack.md`).
- **Spec (`docket-2ht.6`, `docket-2ht`, `docs/specs/bootstrap.md` decisions 5–7)**:
  - *Fixed during visual critique*:
    - Copied `checkins_mock` into `Shell::shot_with` (`crates/docket-window/src/shot.rs`) so `Request::Shot` renders the mockup overlays.
    - Fixed inverted chevron placement (`[mark] [label] [v]`), non-stretching status pills and single-line revision column in wide `TopDrawer`, semantic color roles (`Building` = Yellow `t.colors[0]`, `Stale` = Orange `t.needs_you`), `FooterPopover` right-edge alignment with a 1px divider, distinct open/closed trigger styling, and concise `ui-patterns` copy.
  - *Open*: None. All six required states plus closed ambient state and `today` baseline are pictured at `658` and `1198`, Dark and Light, within the 16-picture cap; `docket-iim`'s update Pill and all other epic pieces are left untouched.
  - *Declined to judge*: Live persistence, outbound Herdr delivery, and dedupe/staleness runtime execution — out of scope for `Design round: mockups only`.
- **Risk**:
  - No persistence, wire format, public API, shared config, or concurrency changes. Every mockup hook is `#[cfg(test)]`-only on a throwaway design branch (`design/docket-2ht.6`), proven safe by `CARGO_BUILD_WARNINGS=deny cargo clippy -p docket-window --all-targets --all-features --locked` and `scripts/guard-text.sh` passing. Discard `f2206cf0ff6e2ec4fba1b20b57347d52f3e464c3` after owner pick.

## Remaining work

- Owner chooses **Option A (`Footer popover`)** or **Option B (`Top drawer`)** from the published pictures.
- Implementation round on a fresh branch builds:
  - Private desktop check-in registry (`<data_dir>/checkins.json`) and viewer unsent-failure queue (`pending-reports.json`) with `(enrollment_id, attempt_id)` deduplication, monotonic generation success preservation, and missed-check-in staleness evaluation via `docket_fsm::machine!`.
  - Chosen window UI with keyboard focus, `Escape` / outside-click dismissal, mutual exclusion with `limit_controls` (if Option A), narrow footer/machine-bar crowding tests with live coordinator controls and far machines, and scrollable list capping for >5 machines.

## Commit and gates

- Branch: `design/docket-2ht.6` (throwaway prototype; do not merge)
- Passing HEAD: `f2206cf0ff6e2ec4fba1b20b57347d52f3e464c3`
- Recorded gates (`flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock` + `closeout.py gate docket-2ht.6`):
  1. `/usr/sbin/mise exec -- cargo fmt --all --check` — exit 0
  2. `CARGO_BUILD_WARNINGS=deny CARGO_BUILD_JOBS=4 nice -n 19 /usr/sbin/mise exec -- cargo clippy -p docket-window --all-targets --all-features --locked` — exit 0
  3. `scripts/guard-text.sh` — exit 0 (`text guard ok (1139 tests, 0 expectations)`)
  4. `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 nice -n 19 /usr/sbin/mise exec -- cargo test -p docket-window --locked checkins` — exit 0
- Gate output: `check_gate docket-2ht.6: ok`, `gates design/docket-2ht.6: ok`
- Main checkout `docket check`: `tickets valid` (only unrelated pre-existing ticket warnings)
- Child terminals started: none. Scratch windows left open: none.
