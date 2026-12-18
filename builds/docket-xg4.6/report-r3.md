# Build report: docket-xg4.6 (Project side — conflict resolution & recapture)

## What changed
Merged `origin/feat/docket-dnc.37.3-split-desk` (`c3af265c3f3115478a220ae0919232c088c568b7`) into `feat/docket-xg4.6-project-side` (`e242a0edd3696666898af89c6e7e23d3f2a9787f`) and resolved the single conflict in `crates/docket-window/src/view/picker/shortcuts.rs` while keeping both sides' behaviour:

- **Conflict resolution (`crates/docket-window/src/view/picker/shortcuts.rs`)**:
  - Kept `docket-iim`'s `update_pill(t, cx)` on the machine side of `machine_row` (`left = match self.update_pill(t, cx) { Some(pill) => row().min_w_0().max_w_full().child(machines).child(pill), None => machines }`), so the update pill remains beside the machine group in all states (with or without pending repo requests) and is measured inside `project_room`.
  - Kept `docket-xg4.6`'s project-side placement: when unwrapped with repos, `request_strip` + `top_bar_divider` render in `project_header` left of the project tabs (budgeted in `project_room`); when wrapped or when `model.repos.is_empty()`, `machine_row` places `left` flush left and `requests` flush right (`w_full().min_w_0().justify_between()`).
- **Previously implemented `docket-xg4.6` changes (unchanged, verified intact after merge):**
  - `crates/docket-window/src/kit.rs`: shared `control_body` + `kit::secondary_with_icon` (auto-merged cleanly with `docket-56b`'s `menu_row_view`).
  - `crates/docket-window/src/view/requests.rs`: `top_bar_divider(t)` and `kit::secondary_with_icon(..., Icon::Plus, label, kit::State::Rest)`.
  - `crates/docket-window/src/input_tests/topbar.rs` & `crates/docket-window/src/input_tests/topbar/request_evidence.rs`: rendered-layout, ink/icon, keyboard, empty-repos, and `Request::Shot` evidence tests.

## Evidence
- **Manifest:** `~/dev/utils/docket/builds/docket-xg4.6/evidence/manifest.json`
- **Captures directory:** `~/dev/utils/docket/builds/docket-xg4.6/evidence/`
- **Recaptured changes** (made-up data via `Request::Shot`, Before at `c3af265c3f3115478a220ae0919232c088c568b7`, After at `e242a0edd3696666898af89c6e7e23d3f2a9787f`, all 8 PNGs visually verified):
  - `docket-xg4.6/1198-dark`: `1198-dark-before.png` → `1198-dark-after.png`
  - `docket-xg4.6/1198-light`: `1198-light-before.png` → `1198-light-after.png`
  - `docket-xg4.6/658-dark`: `658-dark-before.png` → `658-dark-after.png`
  - `docket-xg4.6/658-light`: `658-light-before.png` → `658-light-after.png`
- **Focused cross-feature verification:** `cargo test -p docket-window --locked --lib -- input_tests::topbar input_tests::update_pill input_tests::wake::onboarding input_tests::kit` — 34 passed, 0 failed.

Captured: c3af265c3f3115478a220ae0919232c088c568b7 e242a0edd3696666898af89c6e7e23d3f2a9787f

## Review findings (merge & conflict resolution)
- **Standards:** Clean (`cargo fmt --all --check`, `cargo clippy --workspace --all-targets --all-features --locked`, `scripts/guard-text.sh`, zero `#[expect]`/`#[allow]`).
- **Spec:** Both `docket-xg4.6` ("Project side") and `docket-iim` (machine-bar update pill) retain their exact layout and interaction contracts.
- **Risk:** `machine_row` still returns bare `left` (machines + optional update pill, without `w_full()`) whenever `!self.picker.wrapped && !empty_repos`, so `project_room` accurately accounts for both the update pill and the project-side request cluster; proven at Level 4 by all 34 `topbar`/`update_pill`/`onboarding`/`kit` tests plus the full workspace gate.

## Remaining work
None. Not pushed.

## Commits
- Branch: `feat/docket-xg4.6-project-side`
- Integration tip merged: `c3af265c3f3115478a220ae0919232c088c568b7`
- New HEAD: `e242a0edd3696666898af89c6e7e23d3f2a9787f` — `Merge remote-tracking branch 'origin/feat/docket-dnc.37.3-split-desk' into feat/docket-xg4.6-project-side`

## Final gate output
- **Passing HEAD:** `e242a0edd3696666898af89c6e7e23d3f2a9787f`
- **Command list recorded via `closeout.py` under `flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock`:**
  1. `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` — exit `0`
- **Output:**
  ```text
  check_gate docket-xg4.6: ok
  gates feat/docket-xg4.6-project-side: ok
  ```
- **Gates file:** `~/dev/utils/docket/builds/docket-xg4.6/gates.json`

## Verification summary (`verify-before-claiming`)
- **Changed:** Resolved `crates/docket-window/src/view/picker/shortcuts.rs` merge conflict; recaptured all 8 Before/After PNGs in `~/dev/utils/docket/builds/docket-xg4.6/evidence/`.
- **Verified:** 34 focused `topbar`/`update_pill`/`onboarding`/`kit` tests passed; full `scripts/gate.sh` via `closeout.py` passed at `e242a0edd3696666898af89c6e7e23d3f2a9787f` (exit 0); all 8 recaptured PNGs visually inspected.
- **Not verified:** Live Wayland desktop launch (headless GPUI + `Request::Shot` exercised all views). Browser checks: None.
- **Child terminals / scratch windows:** None started.
