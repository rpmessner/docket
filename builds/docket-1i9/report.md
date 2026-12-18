# Report: docket-1i9

## What changed

- **`docket-core`**
  - `crates/docket-core/src/coordinator/parking.rs`: `parking::change` now returns `parking::Change { config, main, unparked }` with `Change::project()` (derived from the canonical main checkout so worktree unparks report the project's main directory name). `unparked` is set strictly when the FSM emits `Effect::Remove` (`Parked + BringBack => Active`), so `Park`, repeated `Park`, and `BringBack` on an already-`Active` project all report `unparked: false`.
  - `crates/docket-core/src/question/delivery.rs`: added `Wake::Unparked(String)` formatting `[docket] unparked: <project>` (with `route.notice_suffix()` appended by `Wake::attempt` when covered by a global coordinator). Extracted `valid_repo` shared with `Wake::Merged` and `Wake::Closed` to reject empty, `.`, `..`, and non-`[A-Za-z0-9._-]` names before contacting Herdr, and enforced the existing 4096-byte paste ceiling.
  - `crates/docket-core/src/coordinator.rs`: extended `parked_precedes_missing_herdr_and_suppresses_notices` to assert `Wake::Unparked` is rejected on `Route::Parked`.
  - `crates/docket-core/tests/herdr_snapshot.rs`: added fake-Herdr assertions for `Wake::Unparked` on both `Route::Label` and `Route::Covered`.
- **`docket-cli`**
  - `crates/docket-cli/src/write.rs`: on `docket unpark --owner`, when `change.unparked` is true, resolves the coordinator route with `change.config.resolve(root, &docket_core::herdr::snapshot())` and calls `Wake::Unparked(change.project()).attempt(&route)` best-effort (`drop(...)`), never failing the unpark.
  - `crates/docket-cli/tests/unpark_wake.rs`: new fake-Herdr integration suite covering repo coordinator unpark (including from a linked worktree), repeated unpark / already-active no-send, Herdr unavailable (both `hc` failing and `hc` missing from `PATH`), global coordinator fallback, and ignored `hc send` failure.
- **`docket-window`**
  - `crates/docket-window/src/view/picker.rs`: in `Shell::park_project`, when `change.unparked` is true, dispatches `Self::wake(root, None, Wake::Unparked(project), cx)` in the background without altering `refresh_ready` rules or UI state.
  - `crates/docket-window/src/wake.rs`: added `Wake::Unparked` handling in `subjects` and `send_wake` (`routes.repo.address().map(|_| notice.attempt(&routes.repo))`), routing through `Config::resolve` and `Wake::attempt` best-effort with no deferred replay persistence.
  - `crates/docket-window/src/wake/deferred.rs`: added `Wake::Unparked(_)` to the non-persisted `subjects` arm.
  - `crates/docket-window/src/input_tests/wake.rs`: added isolated fake-Herdr window tests `window_unpark_sends_notice_once_and_skips_already_active` (including stale UI "Bring back" after external unpark) and `window_unpark_succeeds_and_sends_nothing_when_herdr_unavailable`, and added `Wake::Unparked` to `unlisted_repo_has_no_wake_target`.

## Evidence

### TDD RED → GREEN trail

1. **`parking::change` (`docket-core`)**
   - **RED**: `cargo test -p docket-core --lib --locked coordinator::parking::tests` failed on `change_reports_unparked_only_on_parked_to_active` (`assertion failed: brought_back.unparked`) with `unparked` stubbed to `false`.
   - **GREEN**: wired `unparked = true` on `Effect::Remove`; re-ran → `2 passed; 0 failed`.
2. **`Wake::Unparked` (`docket-core`)**
   - **RED**: `cargo test -p docket-core --locked --test herdr_snapshot` failed with `Invalid("invalid wake identifier")` with `Wake::Unparked` stubbed into the invalid arm.
   - **GREEN**: implemented `Wake::Unparked` formatting + `valid_repo` validation; re-ran `question::delivery::tests` (`2 passed; 0 failed`) and `herdr_snapshot` (`1 passed; 0 failed`).
3. **CLI `docket unpark --owner` (`docket-cli`)**
   - **RED**: `cargo test -p docket-cli --no-default-features --locked --test unpark_wake` failed on both delivery tests (`left: ""` vs expected `send --json --if working t42 [docket] unparked: alpha\n` and global-coordinator suffix).
   - **GREEN**: wired `crates/docket-cli/src/write.rs`; re-ran `unpark_wake` (`4 passed; 0 failed`) and `stalled::parking_preserves_live_build_and_restores_queue` (`1 passed; 0 failed`).
4. **Window `park_project` (`docket-window`)**
   - **RED**: `cargo test -p docket-window --lib --locked input_tests::wake::window_unpark` failed on `window_unpark_sends_notice_once_and_skips_already_active` (`left: ""` vs `send --json t42 [docket] unparked: alpha\n`).
   - **GREEN**: wired `picker.rs` and `wake.rs`; re-ran `window_unpark` (`2 passed; 0 failed`), `unlisted_repo_has_no_wake_target` (`1 passed; 0 failed`), and `parked_project_` (`2 passed; 0 failed`).

### Final gate

- **Passing HEAD**: `fbd71f5ec111d8d368ad13cd56a13a048acf6618`
- **Command**:
  ```sh
  cd ~/dev/utils/docket && flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-1i9 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
  ```
- **Output** (exit 0, 6m35s):
  ```text
  check_gate docket-1i9: ok
  gates feat/docket-1i9-unpark-wake: ok
  ```

## Review findings

### Standards
- **Fixed**: `clippy::manual_string_new` in `delivery.rs` test (`String::new()`) and `clippy::disallowed_methods` (`unwrap_or_default` on `Result`) in `unpark_wake.rs` test helper (`match` on `ErrorKind::NotFound`).
- **Open**: None. Parking transition stays inside `docket_fsm::machine!` (`Effect::Remove`), crate boundaries and workspace lints hold (`0 expectations`, `lint floor ok`), no `#[allow]` or `#[expect]` added.
- **Declined to judge**: None.
- **Verdict**: Ready.

### Spec
- **Fixed**: None.
- **Open**: None. Matches `docket-1i9` and `brief.md`: `parking::change` reports `Parked -> Active`, `Wake::Unparked` formats `[docket] unparked: <project>` through `Config::resolve` and `Wake::attempt`, both window `park_project` and `docket unpark --owner` send once best-effort only on `Parked -> Active`, Herdr unavailable still unparks and sends nothing, and parking/other notices/`refresh_ready`/UI visuals are unchanged.
- **Declined to judge**: Handling the received notice in coordinator skills (`sk-nz8`, separate ticket).
- **Verdict**: Ready.

### Risk
- **Safety fact**: `Wake::Unparked` never sends on `Park`, already-`Active`, `Route::Parked`, `Route::NotConfigured`, or unreachable Herdr, and never blocks or fails the unpark config update (proven by `parking::tests`, `delivery::tests`, `coordinator::tests`, `herdr_snapshot`, `unpark_wake`, `window_unpark_*`, `parked_project_*`, and full `scripts/gate.sh`).
- **Confirmed risks (open)**: None.
- **Cleared risks**: All callers of `parking::change` (`docket-cli/src/write.rs`, `docket-window/src/view/picker.rs`) and exhaustive `Wake` matches (`delivery.rs`, `wake.rs`, `wake/deferred.rs`) updated and checked with `CARGO_BUILD_WARNINGS=deny cargo clippy --workspace --all-targets --all-features --locked`. Non-isolated window parking test (`parked_project_keeps_pulls_but_leaves_badges_and_questions`) remains isolated from real Herdr via `ordinary_window_tests_cannot_contact_herdr`.
- **Declined to judge**: None.
- **Verdict**: Ready.

## Remaining work

None. No scratch windows or child terminals were started.

## Commits

- `45bc7ff7` — `feat(parking): send unparked wake notice to coordinator (docket-1i9)`
- `fbd71f5e` — `Merge commit '9087e037' into feat/docket-1i9-unpark-wake`
