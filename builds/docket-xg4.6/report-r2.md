# Build report: docket-xg4.6 (Project side)

## What changed
Implemented the owner-approved **Project side** design (`docket-q-1f80ea40f6a78b35`, `5f07c4bbec2c35c4ebb256d958c0db581f92cb7248f206b4676cb988cef9159a`) for **docket-xg4.6** (*Request buttons in the top bar look like a selected tab*, Neon critique F9):

- **`crates/docket-window/src/kit.rs`**: Extracted private `control_body` from `kit::control` so shared control chrome (`face`, `role`, `hit!`, `aria_label`, `focusable`, `tab_stop`, `cursor_pointer`, `hover`, `active`, `focus_visible`, `Busy` shielding) has a single definition, and added `kit::secondary_with_icon(t, id, icon, label, state)` rendering a leading `13px` `t.muted` icon beside a `min_w_0().truncate()` label.
- **`crates/docket-window/src/view/requests.rs`**: Added `top_bar_divider(t)` (`1px × 20px`, `mx(6.)`, `t.border`) and switched `Shell::request_button` from `t.button` + blue `t.accent` border/text override to `kit::secondary_with_icon(..., Icon::Plus, label, kit::State::Rest)` with `max_w(px(210.))`.
- **`crates/docket-window/src/view/picker/shortcuts.rs`**:
  - Extracted `Shell::request_strip`.
  - At wide/unwrapped widths (`>= 1120px`, e.g. `1198px`), moved `request_strip` + `top_bar_divider` into `project_header` immediately left of the project tabs, and subtracted the request cluster + divider + gap width in `project_room`.
  - When wrapped (e.g. `658px`) or when `model.repos.is_empty()` (onboarding the first repository), `machine_row` renders `machines` flush left and `requests` flush right (`w_full().min_w_0().justify_between()`) with no divider.
  - When no local requests exist or when viewing a remote machine, neither the button nor the divider renders.
- **`crates/docket-window/src/input_tests/topbar.rs`** & **`crates/docket-window/src/input_tests/topbar/request_evidence.rs`**:
  - Added TDD window input tests through real rendering (`request_button_uses_project_side_and_secondary_style`, `request_button_renders_without_repos_or_divider`, `request_divider_hides_without_local_requests`, `request_button_fits_with_many_projects_and_opens_by_keyboard`) covering placement, divider visibility, empty-repos fallback, `project_room` overflow budget, long-name truncation (`<= 210px`), keyboard Tab + Enter activation, absence of `t.accent` ink, presence of `t.surface` + `t.muted` ink, and leading `+` icon interior pixels across dark and light themes at `658` and `1198`.
  - Added `request_button_evidence_capture` using the made-up data fixture (`Local`, `studio`, `mini`; repos `acme`, `beacon`, `cobalt`; pending request `atlas-web`) via `docket_wire::Request::Shot`.

## Evidence
- **Manifest:** `~/dev/utils/docket/builds/docket-xg4.6/evidence/manifest.json`
- **Captures directory:** `~/dev/utils/docket/builds/docket-xg4.6/evidence/`
- **Changes captured** (made-up data via `Request::Shot`, distinct Before per change, all 8 PNGs visually verified against the approved `Project side` pictures):
  - `docket-xg4.6/1198-dark`: `1198-dark-before.png` → `1198-dark-after.png`
  - `docket-xg4.6/1198-light`: `1198-light-before.png` → `1198-light-after.png`
  - `docket-xg4.6/658-dark`: `658-dark-before.png` → `658-dark-after.png`
  - `docket-xg4.6/658-light`: `658-light-before.png` → `658-light-after.png`
- **TDD RED → GREEN:**
  - RED (`cargo test -p docket-window --locked --lib request_button_uses_project_side_and_secondary_style` before production edits): failed as expected with `expected Review atlas-web away from machine group at 658: add=Bounds { origin: Point { x: 298px, y: 17px }, size: Size { 30px × 30px } } review=Bounds { origin: Point { x: 340px, y: 17px }, size: Size { 130px × 30px } }`.
  - GREEN: all 12 `topbar` tests, 3 `onboarding` tests, and 13 `kit` tests pass, plus full workspace gate.

Captured: 20a275bb2f500a0759ac8e7eacf4417d186e349e d4d25f91cb48fea9da3e513c7ecb35ea9b71b1fb

## Review findings (`code-review` against `6424850ba2a0b2bfa6d5fd8642c4fd55a492d6a7`)
- **Standards:**
  - *Fixed (Minor):* Extracted `assert_leading_icon` helper in `crates/docket-window/src/input_tests/topbar.rs` using saturating integer arithmetic (`clippy::arithmetic_side_effects` clean) and removed two narrating test comments.
  - *Verified:* Follows `docs/specs/visual-system.md` Decision 1 (shared `kit::control_body`), `AGENTS.md` crate boundaries, zero `#[expect]`/`#[allow]`, no new stateful machine needed (onboarding FSM in `docket-core` unchanged).
  - *Open:* None.
- **Spec (`docket-xg4.6` / `docket-q-1f80ea40f6a78b35` / `docs/specs/visual-system.md`):**
  - *Verified:* Matches approved `Project side` pictures at `1198` (left of thin divider left of project tabs) and `658` (flush right on row 1 opposite machines, no divider), both dark and light; handles empty repos, empty requests, remote machine, long repo names, and crowded project bars without scope creep (`request_detail` left untouched as scoped).
  - *Open:* None.
- **Risk (Blast radius):**
  - *Safety fact (Proof level 4):* `project_room` is only called from `project_header` after `if model.repos.is_empty() { return header; }` and measures `self.machine_row` only when `!self.picker.wrapped`, so `machine_row`'s `w_full().justify_between()` branch never leaks into `project_room` measurement; proven by `request_button_fits_with_many_projects_and_opens_by_keyboard`, `onboarding::*`, and all 13 `input_tests::kit` tests.
  - *Non-obvious change checked:* Switching `request_button` to `kit::secondary_with_icon` makes it keyboard-focusable in top-bar Tab order between `Add machine` and the selected project tab; verified via `request_button_fits_with_many_projects_and_opens_by_keyboard` and existing `arrows_change_project_and_tab_reaches_picker`.
  - *Cleared:* No persistence, wire format, public API, shared config, or concurrency changes.
  - *Open:* None.

## Remaining work
None.

## Commits
- Branch: `feat/docket-xg4.6-project-side`
- Integration tip merged: `20a275bb2f500a0759ac8e7eacf4417d186e349e`
- Commits on branch:
  - `2c8a12499b9ff7aaf10f1cb37e5fd66fb5c87427` — `feat(docket-xg4.6): move repo request button to project side with secondary style`
  - `0c8fd2b5fa0e7f4aa6780cc311abd6082fb6f0b6` — `test(docket-xg4.6): extract leading-icon assertion helper in topbar tests`
  - `d4d25f91cb48fea9da3e513c7ecb35ea9b71b1fb` — `Merge remote-tracking branch 'origin/feat/docket-dnc.37.3-split-desk' into feat/docket-xg4.6-project-side`

## Final gate output
- **Passing HEAD:** `d4d25f91cb48fea9da3e513c7ecb35ea9b71b1fb`
- **Command list recorded via `closeout.py` under `flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock`:**
  1. `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` — exit `0`
- **Output:**
  ```text
  check_gate docket-xg4.6: ok
  gates feat/docket-xg4.6-project-side: ok
  ```
- **Gates file:** `~/dev/utils/docket/builds/docket-xg4.6/gates.json`

## Verification summary (`verify-before-claiming`)
- **Changed:** `crates/docket-window/src/kit.rs`, `crates/docket-window/src/view/requests.rs`, `crates/docket-window/src/view/picker/shortcuts.rs`, `crates/docket-window/src/input_tests/topbar.rs`, `crates/docket-window/src/input_tests/topbar/request_evidence.rs`.
- **Verified:** Full `scripts/gate.sh` via `closeout.py` at `d4d25f91cb48fea9da3e513c7ecb35ea9b71b1fb` (exit 0); all 8 Before/After PNGs (`20a275bb` → `d4d25f91`) and `evidence/manifest.json` inspected visually.
- **Not verified:** Live Wayland desktop launch (not needed; headless GPUI rendering + `Request::Shot` exercised all views). Browser checks: None (native desktop app).
- **Child terminals / scratch windows:** None started.
