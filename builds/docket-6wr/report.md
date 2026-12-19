# Report: docket-6wr (Design round: mockups only)

## What changed

- Added a throwaway `#[cfg(test)]`-only pairing and unpairing mockup harness on branch `design/docket-6wr` (`crates/docket-window/src/pairing_mockup.rs`, `crates/docket-window/src/input_tests/pairing_mockup.rs`, and `#[cfg(test)]` hooks in `lib.rs`, `shot.rs`, `view.rs`, `machines/view.rs`, `machines/view/pull_cards.rs`, `machines/tests.rs`, `input_tests.rs`).
- Rendered 16 whole-window `Request::Shot` captures (`1198×900` and `658×900`, Dark and Light, built with the shared `kit` and `Theme` tokens from `docket-xg4.23`) covering both ends of the one-way ceremony (`my_mac` approving window and `desktop` Local recording machine), active pairing management, irreversible unpair confirmation, offline `Revocation pending`, and 2-minute timeout recovery, alongside shared `Today` baselines.
- Wrote the design pack at `~/dev/utils/docket/builds/docket-6wr/evidence/design-pack.md` with current/proposed data flow, state machines (`docket_core::pull::signed::pairing_machine` + proposed window ceremony machine), two-window pairing and unpairing sequence flows, complete `ui-patterns` state/copy table (including `Empty`, `Unavailable` when Rule 1 gate is off, `Connecting…`, `Confirmed here / waiting for peer`, and `Cancelled`), and rendered `ux-critique` findings.
- No product code is kept from this round (discard branch `design/docket-6wr` after the owner picks an option). No Try it.

## Options and recommendation

Both options share the same non-intrusive entry points using shared `kit::secondary` controls:
- **Far machine (`my_mac` viewing `desktop`)**: a `Pair…` / `Paired` / `Unpair pending` button in the machine strip right before `Refresh`, plus a contextual `Pair windows` secondary button next to the disabled `Approve on desktop` button on `Setup` / `Unpaired` PR cards.
- **Local (`desktop`, recording machine)**: a `Pairing` button in the top machine bar next to `+` (`Pairing` with the `1` waiting badge when an incoming request arrives; `Pairing (1)` when paired).

- **Option 1 — Centered sheet (`ceremony-sheet`) — Recommended**:
  - Opens a centered elevated sheet (`520 px` max width) over a translucent scrim inside the window frame.
  - **Why recommended**: Gives the 32-hex 128-bit verification code (`7F3A-9C14-2B8E-4D01` / `A5E2-6C90-18FB-3D4A`) unmistakable focus, keeps the exact same visual geometry and eye-landing position on **both** `my_mac` and `desktop` when comparing screens side-by-side in person, isolates keyboard focus (`Escape` cancels) so background PR/ticket controls cannot be clicked mid-ceremony, and causes zero layout shift behind the sheet.
- **Option 2 — Inline drawer (`inline-drawer`) — Alternative**:
  - Opens a full-width framed panel (`t.frame(..., true)`) directly below the machine strip (on far views) or top bar (on Local), matching `+ Add machine` (`machine_form`).
  - **Trade-off**: Familiar inline pattern that keeps the `Approve on desktop` pull card or Local board visible below, but shifts the desk down by 150–290 px while open and splits horizontal/stacked layouts across widths during a rare security comparison.

## Evidence

- Local capture folder: `~/dev/utils/docket-pairscreens/.pi/design/docket-6wr` (16 PNGs: 8 at `1198×900`, 8 at `658×900`; Dark and Light; all visually inspected at full size).
- Design pack: `~/dev/utils/docket/builds/docket-6wr/evidence/design-pack.md`.
- Published `pr-assets` commit: `df578592b7b5edee75f9d36b23869c3c89fac8c1` (all 16 published Git blobs verified byte-for-byte via SHA-256 against the local PNGs).

### Option → change mapping

| Option | File in each change folder | Changes covered (alphabetical) |
| --- | --- | --- |
| Today (shared before) | `today.png` | `compare-recording-658-light` (Local `desktop`, 658 Light), `start-1198-dark` (Far `desktop` Pulls, 1198 Dark) |
| Centered sheet (Recommended) | `ceremony-sheet.png` | `compare-approving-1198-dark`, `compare-recording-658-light`, `expired-658-light`, `paired-1198-dark`, `revocation-pending-658-dark`, `start-1198-dark`, `unpair-confirm-1198-light` |
| Inline drawer | `inline-drawer.png` | `compare-approving-1198-dark`, `compare-recording-658-light`, `expired-658-light`, `paired-1198-dark`, `revocation-pending-658-dark`, `start-1198-dark`, `unpair-confirm-1198-light` |

### Pinned captures (16 images, evidence order)

Centered sheet (Recommended; shared `today.png` before the option on first use):

Image: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-6wr/compare-approving-1198-dark/ceremony-sheet.png?raw=true
Image: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-6wr/compare-recording-658-light/today.png?raw=true
Image: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-6wr/compare-recording-658-light/ceremony-sheet.png?raw=true
Image: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-6wr/expired-658-light/ceremony-sheet.png?raw=true
Image: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-6wr/paired-1198-dark/ceremony-sheet.png?raw=true
Image: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-6wr/revocation-pending-658-dark/ceremony-sheet.png?raw=true
Image: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-6wr/start-1198-dark/today.png?raw=true
Image: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-6wr/start-1198-dark/ceremony-sheet.png?raw=true
Image: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-6wr/unpair-confirm-1198-light/ceremony-sheet.png?raw=true

Inline drawer (same shared `today.png` baselines, not repeated):

Image: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-6wr/compare-approving-1198-dark/inline-drawer.png?raw=true
Image: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-6wr/compare-recording-658-light/inline-drawer.png?raw=true
Image: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-6wr/expired-658-light/inline-drawer.png?raw=true
Image: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-6wr/paired-1198-dark/inline-drawer.png?raw=true
Image: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-6wr/revocation-pending-658-dark/inline-drawer.png?raw=true
Image: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-6wr/start-1198-dark/inline-drawer.png?raw=true
Image: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-6wr/unpair-confirm-1198-light/inline-drawer.png?raw=true

## Review findings (against `41af53d4dc3314d3ba7587cb779dde485ad83262`)

- **Standards**:
  - *Fixed*: Split `Shell::render` (`top_panels`), `pairing_mockup::drawer_body` (`drawer_compare` / `place_actions`), and `pairing_and_unpairing_mockup_captures` (`capture_variants`) to stay under Clippy's 100-line limit; placed `#[cfg(test)] pairing_sheet` inside `bottom_panels` to avoid `clippy::cfg_not_test` and `clippy::unused_self`. Zero `#[allow]`, zero `#[expect]`, zero `#[ignore]`; `cargo fmt --all --check`, `lint_floor.py`, `guard-text.sh`, and `cargo clippy -p docket-window --all-targets --all-features --locked` with `CARGO_BUILD_WARNINGS=deny` all pass.
  - *Open*: None.
  - *Deferred to implementation round*: Production `docket_fsm::machine!` for the window pairing UI flow (documented in `design-pack.md`).
- **Spec (`docket-6wr`, `docs/specs/signed-far-approval.md`, `docs/specs/visual-system.md`)**:
  - *Fixed during visual critique*:
    - Replaced `Icon::Error` (`×`) with a circular caution `!` glyph on the in-person comparison warning, `Revocation pending`, and `Irreversible` pills, reserving `×` for actual failures (`Timed out`).
    - Promoted `InlineDrawer`'s header bar to full drawer width so the status pill aligns flush-right with actions, top-aligned the wide Compare block (`items_start`), and moved `Verification code` above the caution callout on narrow `InlineDrawer`.
    - Replaced `Retry notice` on `RevocationPending` with `Close` + `Check desktop` (faithful to `TrustStore::revoke_approving`, which destroys the local key immediately and requires finishing revocation on the recording machine), and set the underlying pull card to `Unpaired`.
    - Matched far PR URL (`demo/docket/pull/42`) and Local repo build limit (`repo_limit = Some(6)`) so fixtures reflect realistic state.
  - *Open for implementation round*: Keyboard focus trap / `Escape` dismissal, multi-pairing list (`Pairing (2)`) on Local, live 1-second fixed-width countdown tick, and reduced-motion static busy edge on `Connecting…` / `Waiting…`.
- **Risk**:
  - No persistence, wire protocol, key provider, or merge-guard changes. Every mockup hook is `#[cfg(test)]`-only on throwaway branch `design/docket-6wr`; default test runs write into a `tempfile::tempdir()` rather than mutating `.pi/design/`.
  - Production implementation remains gated on Rule 1 isolation / hardware key provider verification (`DeploymentGate`) and must keep provisional ceremony keys memory-only until both signed confirmations verify within 120 s.

## Remaining work

- Owner picks **Centered sheet** (`ceremony-sheet`, recommended) or **Inline drawer** (`inline-drawer`) from the published design question.
- Implementation round on a fresh branch from the integration tip wires the chosen UI to `docket_core::pull::signed::{pair, pairing_machine}`, transport exchange for commitments/confirmations/revocation notices, Rule 1 `Unavailable` gate display, multi-pairing list on Local, keyboard/focus and reduced-motion tests, and full Rust gate.

## Commit and final gates

- Throwaway mockup branch: `design/docket-6wr` (do not merge)
- Passing HEAD: `5c85698d32c139735380d02a4210ff45747ab39e` (`design(docket-6wr): add throwaway pairing and unpairing mockup harness`)
- Recorded focused gates via `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-6wr ...)`:
  1. `/usr/sbin/mise exec -- cargo fmt --all --check` — pass
  2. `python3 scripts/lint_floor.py guard/lints.floor.toml Cargo.toml` — pass (`lint floor ok (68 entries, 6 crates)`)
  3. `scripts/guard-text.sh` — pass (`text guard ok (1301 tests, 0 expectations)`)
  4. `timeout 600 nice -n 19 env CARGO_BUILD_JOBS=4 CARGO_BUILD_WARNINGS=deny /usr/sbin/mise exec -- cargo clippy -p docket-window --all-targets --all-features --locked` — pass (0 warnings)
  5. `timeout 600 nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 /usr/sbin/mise exec -- cargo test -p docket-window --lib --locked -- input_tests::pairing_mockup signed_far_approval far_pull_card` — pass (`4 passed; 0 failed`)
- `closeout.py gate` output:
  - `check_gate docket-6wr: ok`
  - `gates design/docket-6wr: ok`
- Main checkout `docket check`: `tickets valid` (only pre-existing unrelated ticket warnings).
- Child terminals started: none. Scratch windows left open: none.
