# Report: docket-lqi.32

## Causes and fixes (product vs. test)

### 1. Colour tests failing on macOS (`zero_count_has_a_neutral_tile`, `check_fill_continues_through_view_run`: `"missing e6e9ef"`)
- **Cause (product + test):** On macOS, `docket_platform::THEME_SOURCE` is `ThemeSource::System`, so `Theme::for_window(window)` resolves `window.appearance()` and discards `model.theme`. GPUI's `HeadlessAppContext` (used by both `Session` in `input_tests` and `Shell::shot()`) always reports `WindowAppearance::Light` and has no API to simulate an appearance change.
  - Both tests set `shell.model.theme = Theme::default().resolve(Some(Dark))`. On Linux (`ThemeSource::File`), `for_window` returned `self` (`DARK`). On macOS (`ThemeSource::System`), `for_window` replaced `DARK` with `LIGHT` during both render and `window_theme()`. The tile/row therefore rendered with `LIGHT.inset_fill()` (`0xeff1f5`), while the test's `match appearance { Dark => t.chrome, Light => t.background }` took the `Dark` arm against `t == LIGHT` and asserted `LIGHT.chrome` (`0xe6e9ef`).
  - This also exposed a real macOS product bug in `Shell::shot()`: capturing an offscreen screenshot of a Dark Mode macOS window rendered in Light Mode because `HeadlessAppContext` always reports `WindowAppearance::Light`.
- **Fix:**
  - `crates/docket-window/src/theme.rs`, `crates/docket-window/src/editor.rs`: added `Theme::pinned()`, `Theme::is_pinned()`, `Theme::for_appearance()`, and `Theme::for_source()` so pinned themes are preserved even under `ThemeSource::System` with `WindowAppearance::Light`.
  - `crates/docket-window/src/lib.rs`, `crates/docket-window/src/view.rs`, `crates/docket-window/src/shot.rs`: recorded `Shell::appearance` from `THEME_SOURCE.appearance(window.appearance())` during render, and in `Shell::shot_with` pinned `model.theme` to `saved.resolve(self.appearance).pinned()` during headless capture (restoring `saved` in the restore callback).
  - `crates/docket-window/src/input_tests/{colours,pull_buttons,pull_buttons/linked,projects,wake,answered}.rs`: called `.pinned()` when tests explicitly set `model.theme` to force Dark/Light rendering.
  - Added Linux-runnable regression tests: `theme::tests::pinned_theme_survives_system_appearance_in_headless_windows` (reproduces the exact `0xe6e9ef` vs `0xeff1f5` mismatch under `ThemeSource::System` + `WindowAppearance::Light`) and dark-appearance preservation in `shot::tests::offscreen_fixture`.

### 2. Two wake tests flaky under load average 27–35 (`coordinator_failures`, `scoped::mac_focus_is_independent_of_live_labels_and_wake`)
- **Cause (product + test):**
  - **Product (`crates/docket-core/src/question/delivery.rs`):** `delivery::get()` used a 500 ms deadline for `herdr::query(&["get", address, "--json"], ...)`. On macOS (and `Recording::Mac` in `mac_focus_is_independent_of_live_labels_and_wake`), `query()` runs two `hc` subprocesses under that single deadline: `hc server status --json` (~240 ms healthy) plus `hc get <address> --json` (~240 ms healthy) = ~480 ms even on an idle Mac, timing out under load.
  - **Product (`crates/docket-window/src/connection.rs`):** `app_running()` gave `herdr-app status` a 2 s timeout (tight under load average 27–35 in `mac_focus_is_independent_of_live_labels_and_wake`, and only called on background threads before a 60 s launcher).
  - **Test infrastructure (`crates/docket-core/src/herdr.rs`):** `Recording::Direct` (used by `coordinator_failures` and other window tests) still used 2 s / 5 s scan deadlines in `coordinator_history`, `stopped_addresses`, and `live_snapshot`, which can expire across ~14 `window_snapshot()` calls under load average 27–35.
- **Fix:**
  - `crates/docket-core/src/question/delivery.rs`: raised `delivery::get()` to 5 s while keeping `asker()`'s best-effort name lookup at 500 ms (`get_within`) so `docket question new` still respects its `< 2s` fallback contract.
  - `crates/docket-window/src/connection.rs`: raised `app_running()` timeout from 2 s to 5 s.
  - `crates/docket-core/src/herdr.rs`: added `scan_deadline(normal)` giving `Recording::Direct` a 30 s scan budget in `coordinator_history`, `stopped_addresses`, and `live_snapshot` (keeping production and `Recording::Mac` budgets and the 500 ms / 750 ms `snapshot_query` retry intact).
  - Added Linux-runnable regression check in `crates/docket-core/tests/herdr_snapshot.rs`: `slow 0.30` (300 ms per `hc` call -> 600 ms > old 500 ms budget) with `Wake::Ready(...).send("t12")` — verified red (`"hc timed out"`) before the fix and green after.

## What the Mac check should run
1. Alone:
   - `cargo test --locked -p docket-window -- input_tests::colours::zero_count_has_a_neutral_tile input_tests::pull_buttons::check_fill_continues_through_view_run input_tests::wake::coordinator_failures input_tests::wake::scoped::mac_focus_is_independent_of_live_labels_and_wake`
2. Full Mac check (3 runs per ticket):
   - `scripts/mac/check.sh --full`

## Commits
Branch: `fix/docket-lqi.32-mac-tests`
Passing HEAD: `5f371699b4ec4e4aa61bc4783a53ebb16d16ccbc`
- `0631b512` `fix(herdr): give Mac wake reads and direct recorders headroom under load (docket-lqi.32)`
- `1d11ada3` `fix(window): pin explicit and snapshot themes against headless light appearance (docket-lqi.32)`
- `6413dccd` `Merge remote-tracking branch 'origin/feat/docket-dnc.37.3-split-desk' into fix/docket-lqi.32-mac-tests`
- `350ddc14` `test(window): pin explicit appearance in answered tab tests (docket-lqi.32)`
- `4d7a2fa9` `fix(herdr): keep 750ms snapshot_query retry inside 2s CLI fallback budget (docket-lqi.32)`
- `5f371699` `fix(delivery): keep 500ms budget for asker() while wake delivery gets 5s (docket-lqi.32)`

## Evidence and final gate
- Command:
  ```sh
  (cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-lqi.32 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh')
  ```
- Output at `5f371699b4ec4e4aa61bc4783a53ebb16d16ccbc`:
  ```text
  check_gate docket-lqi.32: ok
  gates fix/docket-lqi.32-mac-tests: ok
  ```
- Child terminals started: none.

## Review notes
- **Standards:** `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --all-features --locked` (`CARGO_BUILD_WARNINGS=deny`), `cargo deny --locked check`, `lint_floor.py`, and `guard-text.sh` all passed in `scripts/gate.sh`. No new `#[allow]` or `#[expect]`.
- **Spec (`docket-lqi.32`):** Colours themselves are unchanged. Both colour test failures and both wake test load flakes are addressed with Linux-runnable reproductions. Two gate findings caught during verification were fixed before the final gate: (1) keeping `snapshot_query` retry at 750 ms so `docket-cli`'s `unavailable_herdr_falls_back_within_one_budget` stays `< 2s`; (2) keeping `delivery::asker()` at 500 ms so `docket-cli`'s `unavailable_herdr_does_not_hold_creation` stays `< 2s`.
- **Risk:** No persistence, wire format, public API, or config changes. `Shell::shot_with` restores the unpinned `Theme` unconditionally in the `restore` callback. Unverified on this Linux host: actual `work_mac` run of `scripts/mac/check.sh --full`.

## Remaining work
- Run the Mac check on `work_mac` at `5f371699b4ec4e4aa61bc4783a53ebb16d16ccbc`.
