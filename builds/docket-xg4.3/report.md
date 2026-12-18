# Report: docket-xg4.3 (Design round: mockups only)

## What changed
- Built a throwaway `#[cfg(test)]` mockup prototype and offscreen capture harness on `design/docket-xg4.3` (`2ee7b8f74ce2ffe0515a5e49902d0f775b17a133`) across `crates/docket-window/src/pulls.rs`, `crates/docket-window/src/pulls/view.rs`, `crates/docket-window/src/pulls/tests.rs`, `crates/docket-window/src/input_tests.rs`, and `crates/docket-window/src/input_tests/zero_waiting.rs`.
- Wrote the design pack with skip tests (`Data`, `State`, `Flows`), `ui-patterns` screen states and copy for both single-repo (`pull_cards`) and All-projects (`combined_pulls`) Pull requests headers, and visual `ux-critique` findings at `~/dev/utils/docket/builds/docket-xg4.3/design-pack.md`.
- No product code is kept from this round (`WaitingHeaderMockup::default()` is `Current`; non-test builds and default tests render identically to base `f6b8c4e641655e3f460219efac7112562e2883a9`). No `Try it` preview.

## Options and recommendation

### Option → change mapping
- **Local capture folder:** `~/dev/utils/docket-zerowaiting/.pi/design/docket-xg4.3`
- **Changes (5 views, 3 files per change = 15 PNGs total):**
  - `1198-dark` — Split view, dark theme, `0 waiting` (`#14` and `#15` both `Approved on Local`)
  - `1198-light` — Split view, light theme, `0 waiting`
  - `658-dark` — Narrow Decisions view, dark theme, `0 waiting`
  - `658-light` — Narrow Decisions view, light theme, `0 waiting`
  - `1198-dark-one-waiting` — Split view, dark theme, `1 waiting` (`#15` unapproved, `#14` approved)
- **Options:**
  - **Today (`current.png`):** Baseline. `"0 waiting"` renders in warm coral `t.needs_you` at `12px` (`text_xs`) next to larger `14px` (`text_sm`) `read 12s ago` with no `·` separator.
  - **Option A — Muted zero (`muted-zero.png`):** Minimal, literal fix for `docket-xg4.3`. At `0 waiting`: `"0 waiting · read 12s ago"` in uniform `t.muted` (`text_sm`, `text_xs` when `< 400px`). At `1+ waiting`: `"{count} waiting"` in `t.needs_you` (`FontWeight::MEDIUM`) + muted `"· read 12s ago"`. Same rule on All projects (`"0 waiting · Oldest first"` muted; `"{count} waiting"` in `t.needs_you` above zero).
  - **Option B — Pill above zero (`pill-above-zero.png`, Recommended):** Follows `docs/specs/visual-system.md` Decision 4 ("Something waiting on the owner: the tinted pill, shown only when the count is above zero ... separators between facts are ` · `") and Decision 3 (colour is never alone). At `0 waiting`: drops the zero digit and renders calm muted `"Nothing waiting · read 12s ago"` (matching Questions, Your steps, and Work approvals prose). At `1+ waiting`: renders `t.pill(t.needs_you)` (`[1 waiting]` tinted attention pill) + muted `"· read 12s ago"`. Same rule on All projects.

### Recommendation
Recommend **Option B (`pill-above-zero`)**:
- Aligns directly with the approved visual system (`docs/specs/visual-system.md` Decision 4: tinted pill exclusively when waiting `> 0`, `·` fact separator; Decision 3: pill container shape + colour so waiting state stays distinguishable in greyscale).
- Creates one consistent attention language from top bar (`harbour [1]`) → tab (`Pull requests [1]`) → pane header (`[1 waiting]`), and disappears cleanly into calm muted `"Nothing waiting · read 12s ago"` when clear.
- Still answers "do any of the open PR cards below need me?" at a glance without reading individual card buttons.

Pick **Option A (`muted-zero`)** if you prefer keeping the literal numeric `"0 waiting"` readout and avoiding a tinted pill directly underneath the `Pull requests [1]` tab badge.

## Evidence
- **Published `pr-assets` commit:** `616bef90fa3cd219b41fd652fce7999c64803a5b` (all 15 published Git blobs verified byte-for-byte against local PNGs via SHA-256).
- **Capture details:** Real headless GPUI whole-window `Request::Shot` at `1×` scale, made-up `harbour` repository (`#14`, `#15`), `1198×780` and `658×780`, dark and light themes. Inspected all 15 PNGs visually: zero clipping, zero overlap, `cache.error.is_none()` asserted before capture.

Image: https://github.com/rpmessner/docket/blob/616bef90fa3cd219b41fd652fce7999c64803a5b/docket-xg4.3/1198-dark/current.png?raw=true
Image: https://github.com/rpmessner/docket/blob/616bef90fa3cd219b41fd652fce7999c64803a5b/docket-xg4.3/1198-dark/muted-zero.png?raw=true
Image: https://github.com/rpmessner/docket/blob/616bef90fa3cd219b41fd652fce7999c64803a5b/docket-xg4.3/1198-dark/pill-above-zero.png?raw=true
Image: https://github.com/rpmessner/docket/blob/616bef90fa3cd219b41fd652fce7999c64803a5b/docket-xg4.3/1198-light/current.png?raw=true
Image: https://github.com/rpmessner/docket/blob/616bef90fa3cd219b41fd652fce7999c64803a5b/docket-xg4.3/1198-light/muted-zero.png?raw=true
Image: https://github.com/rpmessner/docket/blob/616bef90fa3cd219b41fd652fce7999c64803a5b/docket-xg4.3/1198-light/pill-above-zero.png?raw=true
Image: https://github.com/rpmessner/docket/blob/616bef90fa3cd219b41fd652fce7999c64803a5b/docket-xg4.3/658-dark/current.png?raw=true
Image: https://github.com/rpmessner/docket/blob/616bef90fa3cd219b41fd652fce7999c64803a5b/docket-xg4.3/658-dark/muted-zero.png?raw=true
Image: https://github.com/rpmessner/docket/blob/616bef90fa3cd219b41fd652fce7999c64803a5b/docket-xg4.3/658-dark/pill-above-zero.png?raw=true
Image: https://github.com/rpmessner/docket/blob/616bef90fa3cd219b41fd652fce7999c64803a5b/docket-xg4.3/658-light/current.png?raw=true
Image: https://github.com/rpmessner/docket/blob/616bef90fa3cd219b41fd652fce7999c64803a5b/docket-xg4.3/658-light/muted-zero.png?raw=true
Image: https://github.com/rpmessner/docket/blob/616bef90fa3cd219b41fd652fce7999c64803a5b/docket-xg4.3/658-light/pill-above-zero.png?raw=true
Image: https://github.com/rpmessner/docket/blob/616bef90fa3cd219b41fd652fce7999c64803a5b/docket-xg4.3/1198-dark-one-waiting/current.png?raw=true
Image: https://github.com/rpmessner/docket/blob/616bef90fa3cd219b41fd652fce7999c64803a5b/docket-xg4.3/1198-dark-one-waiting/muted-zero.png?raw=true
Image: https://github.com/rpmessner/docket/blob/616bef90fa3cd219b41fd652fce7999c64803a5b/docket-xg4.3/1198-dark-one-waiting/pill-above-zero.png?raw=true

## Review findings (`code-review` against `f6b8c4e641655e3f460219efac7112562e2883a9`)
- **Standards:**
  - *Fixed:* Replaced initial `std::cell::Cell` thread-local toggle (`clippy::disallowed_types`) with a `#[cfg(test)]` field `waiting_header_mockup: WaitingHeaderMockup` on `pulls::Feed`; resolved `clippy::let_underscore_untyped`, `clippy::used_underscore_binding`, and `unused_mut` with typed bindings inside `push_combined_waiting` and `push_waiting_header`; formatted with `cargo fmt --all`. Zero warnings, zero `#[allow]`/`#[expect]`.
  - *Open (Minor):* `waiting_header_mockup` and `combined_waiting_mockup` in `crates/docket-window/src/pulls/view.rs` duplicate the 14-line `match mode` count-element builder. Acceptable on this throwaway mockup branch; the implementation round should share one helper across `pull_cards` and `combined_pulls`.
  - *Verdict:* Ready.
- **Spec (`docket-xg4.3`, `docket-xg4`, Neon F1, `visual-system.md`):**
  - *Fixed:* Resuming from the paused pi session revealed its `today` captures showed `Stale · gh not installed` because `seed_harbour_pulls` ran before clicking `Pull requests` (which fired `Trigger::Enter`). Moved seeding after tab activation + `run_until_parked()`, cleared `feed.requested`, and asserted `shell.pulls.checked(&repo_root)` before every capture.
  - *Open:* None.
  - *Declined to judge:* Separate All-projects Pull requests screenshot (capped at 15/16 pictures on single-repo `0 waiting` across 658/1198 dark/light + `1 waiting`; All-projects PR header styling is specified in `design-pack.md` and mocked in `combined_waiting_mockup`, while All-projects PR card overhaul is tracked separately under Neon F2).
  - *Verdict:* Ready.
- **Risk:**
  - *Findings:* None. No persistence, wire format, public API, shared config, or concurrency changes. Safety fact: `WaitingHeaderMockup::default()` is `Current`, returning `None` from both `#[cfg(test)]` hooks so production and default test rendering are unchanged — verified by `cargo clippy -p docket-window --all-targets --locked` and `cargo test -p docket-window --locked --lib pulls::tests` (16 passed, 0 failed).
  - *Verdict:* Ready.

## Remaining work
- Owner picks between **Option A (`muted-zero`)** and **Option B (`pill-above-zero`)**.
- Implementation round applies the chosen styling to both `pull_cards` and `combined_pulls` in `crates/docket-window/src/pulls/view.rs` via one shared waiting-count helper on a fresh branch, adds colour/rendering tests for both `0 waiting` and `1 waiting`, and runs the full `scripts/gate.sh`.

## Commit and final gate output
- **Branch / passing HEAD:** `design/docket-xg4.3` @ `2ee7b8f74ce2ffe0515a5e49902d0f775b17a133`
- **Commit:** `2ee7b8f7` — `design(docket-xg4.3): throwaway mockup harness for Pull requests zero-waiting header`
- **Scratch windows / child terminals:** None started.
- **Recorded gates (`closeout.py gate docket-xg4.3` at `2ee7b8f74ce2ffe0515a5e49902d0f775b17a133`; no full gate in this mockup-only round):**
  1. `/usr/sbin/mise exec -- cargo fmt --all --check` — pass
  2. `nice -n 19 env CARGO_BUILD_JOBS=4 CARGO_BUILD_WARNINGS=deny /usr/sbin/mise exec -- cargo clippy -p docket-window --all-targets --locked` — pass
  3. `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 /usr/sbin/mise exec -- cargo test -p docket-window --locked --lib pulls::tests` — pass (16 passed, 0 failed)
  4. `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 /usr/sbin/mise exec -- cargo test -p docket-window --locked --lib input_tests::zero_waiting` — pass (1 passed, 0 failed)
  - `closeout.py` output:
    - `check_gate docket-xg4.3: ok`
    - `gates design/docket-xg4.3: ok`
