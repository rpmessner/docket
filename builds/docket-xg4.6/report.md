# Build report: docket-xg4.6 (Design round: mockups only)

## Summary
Produced mockups and a design pack for **docket-xg4.6** (*Request buttons in the top bar look like a selected tab*, Neon critique F9). No product code is kept from this round; the throwaway prototype commit lives on `design/docket-xg4.6` in `~/dev/utils/docket-requestbtns`.

- **Design pack:** `~/dev/utils/docket/builds/docket-xg4.6/design-pack.md`
- **Image folder:** `~/dev/utils/docket-requestbtns/.pi/design/docket-xg4.6`
- **Published `pr-assets` commit:** `45e4d1db598c9bae0e0eb21814048940a68f1d65`

## Options and recommendation

All three options fix F9 by replacing the legacy `t.button` + blue `t.accent` border/text override with `kit::secondary` (`32px` height, `5px` radius, `t.surface` fill, `t.muted` `1px` border, `t.foreground` text, standard hover/active/focus ring), reserving blue active outlines exclusively for the selected machine and project tabs, and clearly separating pending repo requests from the machine switcher:

| Option | File / variant | Summary |
| --- | --- | --- |
| Baseline | `current` (`today`) | Current UI: `Review atlas-web` sits `8px` right of `+` with a blue `t.accent` border and blue text matching the selected `Local` and `acme` tabs |
| **Option A (Recommended)** | `divider-plain` | Keeps `Review <repo>` after the machine group (matching its `Local`-machine scope), separated from `+` by a `1px × 20px` vertical divider (`t.border`, `14px` horizontal clearance each side), styled as a plain `kit::secondary` button with no extra icon or badge |
| Option B (Alternative 1) | `divider-new-pill` | Same left placement and `1px × 20px` vertical divider as Option A, with a trailing `New` pill (`t.pill(t.needs_you)`) inside `kit::secondary` — reuses docket's existing waiting-on-you pill token with an explicit word (`New`) so colour is never alone (`docs/specs/visual-system.md` Decision 3) |
| Option C (Alternative 2) | `project-side` | Moves `Review <repo>` out of the machine group onto the project side of the top bar (left of the project tabs separated by a `1px × 20px` divider at `1198px`, and flush-right on row 1 opposite machines when wrapped at `658px` or when no repos exist yet), styled as `kit::secondary` with a leading `Icon::Plus` (`13px`, `t.muted`) |

**Recommendation:** **Option A (`divider-plain`)**. It directly answers `docket-xg4.6` ("Separate it from the machine group and give it a plain action style"), uses `kit::secondary` verbatim with zero new visual primitives, stays beside `Local` (where onboarding requests originate), and keeps the top bar calm so active Decisions in the right pane retain primary visual emphasis. Pick **Option B (`divider-new-pill`)** if you want incoming repo requests to carry the same warm attention cue as waiting counts without borrowing selected-tab blue, or **Option C (`project-side`)** if you prefer grouping incoming repo requests with the project strip they will join.

## Evidence (16 captures, `Request::Shot`, made-up data)

All 16 whole-window PNGs were captured via `docket_wire::Request::Shot` at `658×720` and `1198×720` in both dark and light themes using made-up data (`Local`, `studio`, `mini`; repos `acme`, `beacon`, `cobalt`; pending request `atlas-web`), inspected visually across all active `ux-critique` lenses, and published to `pr-assets` at `45e4d1db598c9bae0e0eb21814048940a68f1d65`:

- Folder: `~/dev/utils/docket-requestbtns/.pi/design/docket-xg4.6`
- Option → change/file mapping:
  - Baseline (`today`) → `current.png` across `1198-dark`, `1198-light`, `658-dark`, `658-light`
  - Option A — Divider + plain button (`divider-plain`, recommended) → `divider-plain.png` across `1198-dark`, `1198-light`, `658-dark`, `658-light`
  - Option B — Divider + `New` badge (`divider-new-pill`) → `divider-new-pill.png` across `1198-dark`, `1198-light`, `658-dark`, `658-light`
  - Option C — Project side + leading `+` (`project-side`) → `project-side.png` across `1198-dark`, `1198-light`, `658-dark`, `658-light`

Image: https://github.com/rpmessner/docket/blob/45e4d1db598c9bae0e0eb21814048940a68f1d65/docket-xg4.6/1198-dark/current.png?raw=true
Image: https://github.com/rpmessner/docket/blob/45e4d1db598c9bae0e0eb21814048940a68f1d65/docket-xg4.6/1198-dark/divider-plain.png?raw=true
Image: https://github.com/rpmessner/docket/blob/45e4d1db598c9bae0e0eb21814048940a68f1d65/docket-xg4.6/1198-dark/divider-new-pill.png?raw=true
Image: https://github.com/rpmessner/docket/blob/45e4d1db598c9bae0e0eb21814048940a68f1d65/docket-xg4.6/1198-dark/project-side.png?raw=true
Image: https://github.com/rpmessner/docket/blob/45e4d1db598c9bae0e0eb21814048940a68f1d65/docket-xg4.6/1198-light/current.png?raw=true
Image: https://github.com/rpmessner/docket/blob/45e4d1db598c9bae0e0eb21814048940a68f1d65/docket-xg4.6/1198-light/divider-plain.png?raw=true
Image: https://github.com/rpmessner/docket/blob/45e4d1db598c9bae0e0eb21814048940a68f1d65/docket-xg4.6/1198-light/divider-new-pill.png?raw=true
Image: https://github.com/rpmessner/docket/blob/45e4d1db598c9bae0e0eb21814048940a68f1d65/docket-xg4.6/1198-light/project-side.png?raw=true
Image: https://github.com/rpmessner/docket/blob/45e4d1db598c9bae0e0eb21814048940a68f1d65/docket-xg4.6/658-dark/current.png?raw=true
Image: https://github.com/rpmessner/docket/blob/45e4d1db598c9bae0e0eb21814048940a68f1d65/docket-xg4.6/658-dark/divider-plain.png?raw=true
Image: https://github.com/rpmessner/docket/blob/45e4d1db598c9bae0e0eb21814048940a68f1d65/docket-xg4.6/658-dark/divider-new-pill.png?raw=true
Image: https://github.com/rpmessner/docket/blob/45e4d1db598c9bae0e0eb21814048940a68f1d65/docket-xg4.6/658-dark/project-side.png?raw=true
Image: https://github.com/rpmessner/docket/blob/45e4d1db598c9bae0e0eb21814048940a68f1d65/docket-xg4.6/658-light/current.png?raw=true
Image: https://github.com/rpmessner/docket/blob/45e4d1db598c9bae0e0eb21814048940a68f1d65/docket-xg4.6/658-light/divider-plain.png?raw=true
Image: https://github.com/rpmessner/docket/blob/45e4d1db598c9bae0e0eb21814048940a68f1d65/docket-xg4.6/658-light/divider-new-pill.png?raw=true
Image: https://github.com/rpmessner/docket/blob/45e4d1db598c9bae0e0eb21814048940a68f1d65/docket-xg4.6/658-light/project-side.png?raw=true

## Review findings (`code-review` against `f6b8c4e641655e3f460219efac7112562e2883a9`)

- **Standards:**
  - *Fixed:* Removed `#[cfg(not(test))]` (`clippy::cfg_not_test`), replaced `serde_json::json!` (`clippy::disallowed_types`) with a typed `SeedRequest` struct at module scope (`clippy::items_after_statements`), removed `#[ignore]` flagged by `scripts/guard-text.sh`, and ran `cargo fmt --all`.
  - *Open (Minor, throwaway mockup branch only):* `Picker.request_mockup: u8` and `kit::secondary_with_addons` exist only to render all 4 mockup variants in one test without dead-code warnings; the real implementation build discards them and uses `kit::secondary` (or extends `kit::control` if an addon option is picked).
- **Spec (`docket-xg4.6` / F9 / `docs/specs/visual-system.md`):**
  - *Fixed:* Replaced an earlier draft's bare `7px` coral dot (`Theme::spot(t.needs_you)`) with `divider-new-pill` (`t.pill(t.needs_you)` + word `New`) so Option B obeys Decision 3 ("Colour is never alone") and does not collide in shape with `Local`'s green online dot.
  - *Fixed:* Added an `empty_repos` fallback in `machine_row` for `project-side` so onboarding the first repository still renders the request button when `model.repos.is_empty()`, and unified divider margins to `mx(6.)` (`14px` spacing each side).
  - *Verified:* All three options render `Review atlas-web` as a `kit::secondary` action clearly separated from the machine tabs at `658` and `1198` in both dark and light themes; `Local` and `acme` remain the only blue-outlined active selections.
  - *Open:* None.
- **Risk (persistence, wire formats, public APIs, shared config, concurrency):**
  - *Fixed:* Replaced a prior process-global `static AtomicU8` (`REQUEST_MOCKUP`) with per-instance `Picker.request_mockup` on `Shell` so parallel unit tests (`onboarding`, `topbar`, `capture_request_button_options`) share zero mutable state.
  - *Verified:* No persistence, wire format, public API, or shared config changes. Existing `onboarding` (3 passed) and `topbar` (7 passed) tests pass unchanged.

## Remaining work
1. Coordinator asks the owner to pick between Option A (`divider-plain`), Option B (`divider-new-pill`), and Option C (`project-side`) using the published pictures.
2. Implementation build applies the chosen option on a fresh branch, adds top-bar assertions verifying separation and secondary button styling (plus `empty_repos` coverage if `project-side` is chosen), and runs the full `scripts/gate.sh`.

## Commits and final gates

- Branch: `design/docket-xg4.6`
- Base: `f6b8c4e641655e3f460219efac7112562e2883a9`
- Commit: `3e1ffa603a7830d2e862367a9842644ed8074b92` — `design(docket-xg4.6): prototype top-bar request button options and captures`
- Passing HEAD: `3e1ffa603a7830d2e862367a9842644ed8074b92`
- Recorded via `flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock` + `closeout.py gate docket-xg4.6` (`check_gate docket-xg4.6: ok`, `gates design/docket-xg4.6: ok`):
  1. `nice -n 19 env CARGO_BUILD_JOBS=4 /usr/sbin/mise exec -- cargo fmt --all --check` — pass
  2. `nice -n 19 env CARGO_BUILD_JOBS=4 CARGO_BUILD_WARNINGS=deny /usr/sbin/mise exec -- cargo clippy -p docket-window --all-targets --locked` — pass
  3. `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 /usr/sbin/mise exec -- cargo test -p docket-window --locked --lib capture_request_button_options` — pass (1 passed, 0 failed)
  4. `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 /usr/sbin/mise exec -- cargo test -p docket-window --locked --lib onboarding` — pass (3 passed, 0 failed)
  5. `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 /usr/sbin/mise exec -- cargo test -p docket-window --locked --lib topbar` — pass (7 passed, 0 failed)
  6. `scripts/guard-text.sh` — pass (`text guard ok (1139 tests, 0 expectations)`)
- Scratch windows / child terminals: none started.
