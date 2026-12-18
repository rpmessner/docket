# Report: docket-2ht.7 (Design round — mockups only)

## What changed

- Produced whole-window Rail kit mockups (16 PNGs, within the 16-picture cap) via `Request::Shot` at `1198×810` and `658×810` in Dark and Light themes, comparing **Today**, **Option A (`Strip sub-row`)**, and **Option B (`Strip pill + popover`)** across seven changes covering every distinct far-tab version line state: `Updating` (with full 40-char revisions in Details), `Ready to relaunch`, `Retrying: build` with closed peer window (`installed CLI` label, Details open in Light), `Waiting for reconnect` (offline peer retaining last-known revision and age), `Waiting for hook update` (same visual treatment as `Waiting for fork`), `Automatic updates not enabled` (longest phrase at `658px`), and `Version unknown` (offline peer with no reported revision, Details open at `658px`).
- Wrote the design pack at `~/dev/utils/docket/builds/docket-2ht.7/evidence/design-pack.md` drawn from the codebase at `41af53d4`, covering Data (`docket_core::remote::Overview`, `docket_wire::SOURCE_SHA` / `WindowState.source_sha`, `schedule-status.json`, `checkins.json`, plus proposed optional `Overview.revision` and in-memory `Session.revision_view`), State (`machines/link.rs` Now + proposed `docket_fsm::machine!` revision comparison machine enforcing clear-only-after-fresh-agreement), Flows (rollout to agreement + closed-CLI failure and offline retention paths), UI state/copy table (`ui-patterns`), and rendered visual critique (`ux-critique`).
- Committed the throwaway `#[cfg(test)]`-gated mockup harness on `design/docket-2ht.7` at `077c0033e63dd8a46c07a6bfffdd95b39cbea5c6`. No product code is kept from this round; discard this branch after the owner picks an option. No Try it.
- Coordinator published all 16 PNGs to `pr-assets` at `df578592b7b5edee75f9d36b23869c3c89fac8c1` (verified byte-for-byte against local `.pi/design/docket-2ht.7`).

## Options and recommendation

- **Today (`today`)**:
  - Far tab's `machine_strip` shows only `Actions apply to cedar_mac only.`, project/ticket read age, and `Refresh`. Also represents the cleared state once a fresh read confirms matching running revisions.
- **Option A — Strip sub-row (`strip-subrow`) — Recommended**:
  - Adds a dedicated, full-width version line directly beneath `machine_strip` (`bg(t.surface)`, 3px semantic left accent, crisp 1px top/bottom hairlines) only when running revisions differ or are unknown.
  - Shows semantic mark, distinct monospace short SHAs (`Here c7e4a92 · cedar_mac 8f3c2a1`, or `cedar_mac CLI 8f3c2a1` when the peer window is closed, or `(last known 14m ago)` while offline), status pill (`t.pill(color)`), and a right-aligned `Details ▾` disclosure button.
  - Opening `Details` expands an inline inset directly underneath with aligned full 40-char SHAs (`Here (running window)` vs peer running / installed CLI / last known / unreachable) and a concise status note.
  - **Why Option A**: Reads immediately as a dedicated version line across both `1198px` and `658px`, fits even the longest phrases (`Automatic updates not enabled`, `(last known 14m ago) · Waiting for reconnect`) cleanly on one line without competing with `Actions apply...` or `Tickets read 12s ago`, never covers ticket or decision cards when Details is open, and disappears completely on fresh agreement.
- **Option B — Strip pill + popover (`strip-popover`) — Alternative**:
  - Renders a compact bordered interactive chip (`[mark] Here SHORT · NAME SHORT · PHRASE [▾]`) inline inside `machine_strip` at `1198px` (zero extra vertical height) and wrapped onto a second compact chip row inside `machine_strip` at `658px`.
  - Clicking opens a floating `kit::menu_panel` popover anchored directly beneath the pill (matching `docket-2ht.6`'s Footer Popover idiom) showing the `"Revisions"` header, status pill, full 40-char SHAs, and status note with zero layout shift on the board.
  - **Trade-off**: Costs 0px vertical height at `1198px` and never shifts the board when opened, but increases horizontal crowding on the wide strip and covers the top board rows while open.

Both options strictly follow `crates/docket-window/src/theme.rs` semantic color roles (`Yellow` = `Updating`, `Green` = `Ready to relaunch`, `Red` = `Retrying: STAGE`, `Orange` = `Waiting for reconnect` / `Waiting for fork` / `Waiting for hook update` / `Version unknown`, `Muted` = `Automatic updates not enabled`), keep compatible far actions available during rollout, avoid false relaunch buttons on the local window, never claim a closed peer window is running, and leave `docket-iim`'s update Pill untouched. `Waiting for fork` shares the exact same visual treatment as `Waiting for hook update` (pictured here because it is longer).

## Evidence

- Local worktree image folder: `~/dev/utils/docket-farrevs/.pi/design/docket-2ht.7` (16 PNGs, verified `1198×810` and `658×810`, 8-bit RGBA)
- Design pack: `~/dev/utils/docket/builds/docket-2ht.7/evidence/design-pack.md`
- Published `pr-assets` commit: `df578592b7b5edee75f9d36b23869c3c89fac8c1` (all 16 blobs verified byte-for-byte identical to local PNGs)

### Option → change mapping

| Option | Local folder | Published `pr-assets` path | Changes covered |
| --- | --- | --- | --- |
| Today | `today/` | `docket-2ht.7/{ready-658-light,updating-details-1198-dark}/today.png` | `1198-dark` (`updating-details-1198-dark/today.png`), `658-light` (`ready-658-light/today.png`) |
| Option A: Strip sub-row (Recommended) | `strip-subrow/` | `docket-2ht.7/<change>/strip-subrow.png` | `not-enabled-658-light`, `ready-658-light`, `retrying-cli-1198-light`, `updating-details-1198-dark`, `version-unknown-658-dark`, `waiting-hook-1198-dark`, `waiting-reconnect-658-dark` |
| Option B: Strip pill + popover | `strip-popover/` | `docket-2ht.7/<change>/strip-popover.png` | `not-enabled-658-light`, `ready-658-light`, `retrying-cli-1198-light`, `updating-details-1198-dark`, `version-unknown-658-dark`, `waiting-hook-1198-dark`, `waiting-reconnect-658-dark` |

### Pinned image URLs (evidence order)

Image: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-2ht.7/not-enabled-658-light/strip-subrow.png?raw=true
Image: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-2ht.7/ready-658-light/today.png?raw=true
Image: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-2ht.7/ready-658-light/strip-subrow.png?raw=true
Image: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-2ht.7/retrying-cli-1198-light/strip-subrow.png?raw=true
Image: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-2ht.7/updating-details-1198-dark/today.png?raw=true
Image: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-2ht.7/updating-details-1198-dark/strip-subrow.png?raw=true
Image: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-2ht.7/version-unknown-658-dark/strip-subrow.png?raw=true
Image: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-2ht.7/waiting-hook-1198-dark/strip-subrow.png?raw=true
Image: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-2ht.7/waiting-reconnect-658-dark/strip-subrow.png?raw=true
Image: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-2ht.7/not-enabled-658-light/strip-popover.png?raw=true
Image: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-2ht.7/ready-658-light/strip-popover.png?raw=true
Image: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-2ht.7/retrying-cli-1198-light/strip-popover.png?raw=true
Image: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-2ht.7/updating-details-1198-dark/strip-popover.png?raw=true
Image: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-2ht.7/version-unknown-658-dark/strip-popover.png?raw=true
Image: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-2ht.7/waiting-hook-1198-dark/strip-popover.png?raw=true
Image: https://github.com/rpmessner/docket/blob/df578592b7b5edee75f9d36b23869c3c89fac8c1/docket-2ht.7/waiting-reconnect-658-dark/strip-popover.png?raw=true

## Review notes (against `41af53d4dc3314d3ba7587cb779dde485ad83262`)

- **Standards**:
  - *Fixed*:
    - Extracted `render_subrow_details` in `crates/docket-window/src/far_revs_mockup.rs` to satisfy `clippy::too_many_lines` without any `#[allow]` or `#[expect]` attributes (text-guard expectations stay at baseline 0).
    - Replaced redundant closure with `Styled::border_b_1` and removed redundant `gpui::Context` import/qualifications.
    - Added unit test `short_pair_extends_past_seven_chars_on_prefix_collision_and_covers_all_phrases` covering `Phrase::WaitingForFork` and colliding 7-char SHA prefix extension; no `#[ignore]` used (when `FAR_REVS_OUT` is unset, captures render into a `tempfile::tempdir()`).
  - *Open*: None.
  - *Declined to judge*: `docket_fsm::machine!` runtime revision comparison and wire serialization — deferred to the implementation round (documented in `design-pack.md`).
- **Spec (`docket-2ht.7`, `docket-2ht`, `docs/specs/bootstrap.md` decisions 5–7)**:
  - *Fixed during visual critique*:
    - Anchored Option B's popover directly to its trigger wrapper via `.relative()` + `gpui::deferred(div().absolute().left_0().top(px(30.)))` after the first capture showed a hardcoded offset covering the trigger chip on the three-line offline `658px` strip.
    - Renamed Option B's popover header from `"Running revisions"` to `"Revisions"` so closed-peer (`installed CLI`) and unreachable (`Version unknown`) states never imply a running peer window.
    - Raised resting/emphasized border contrast on both options to `t.control_border()` / semantic `color` (>= 3:1 WCAG AA) and added a 1px `t.border` bottom hairline on `strip-subrow` for clean dark-theme separation from `t.well`.
  - *Open*: None. All required phrases/states, closed-CLI labeling, unreachable last-known + `Version unknown`, full 40-char revisions in details, both themes, and both widths (`658` and `1198`) are covered within 16 PNGs using made-up machines (`cedar_mac`, `maple_mac`) and fictional rail data.
- **UX (`ux-critique` across all 6 visual lenses; `critique-brand-consistency` skipped because no `mood.md`/`voice.md`/`tokens.md` exist)**:
  - *Fixed*: Popover overlap on offline narrow strip, flush left alignment of popover to pill, header accuracy (`Revisions`), dark-mode border contrast, bottom edge separation on dark sub-row.
  - *Open trade-offs for owner pick*: Sub-row height cost (30px collapsed, ~84px expanded) vs. Popover wide-strip density and temporary board overlap while open.
- **Risk**:
  - Zero production code impact: all mockup hooks are `#[cfg(test)]`-only on throwaway branch `design/docket-2ht.7` (`077c0033e63dd8a46c07a6bfffdd95b39cbea5c6`). Discard this branch after owner selection.

## Remaining work

- Owner chooses **Option A (`Strip sub-row`)** or **Option B (`Strip pill + popover`)** from the published pictures.
- Implementation round on a fresh branch builds:
  - Optional `Overview.revision: Option<PeerRevision>` in `docket-core::remote` and `docket-cli::remote` (reading running window SHA from `docket ui state`, falling back to `docket_wire::SOURCE_SHA` as `installed_cli` when closed, plus bounded local updater status/enrollment state).
  - `docket_fsm::machine!` comparison state machine in `docket-core` enforcing distinct short SHAs, clear-only-after-fresh-agreement, and offline retention of last-known revision/age or `Version unknown`.
  - Chosen far-tab UI in `docket-window` with keyboard focus, `aria-expanded`, `Escape` / outside-click dismissal (if Option B), and full before/after captures of every phrase (including `Waiting for fork` separately alongside `Waiting for hook update`).

## Commit and gates

- Branch: `design/docket-2ht.7` (throwaway prototype; do not merge)
- Passing HEAD: `077c0033e63dd8a46c07a6bfffdd95b39cbea5c6`
- Recorded gates (`closeout.py gate docket-2ht.7` in `~/dev/utils/docket`, executed in `~/dev/utils/docket-farrevs`):
  1. `/usr/sbin/mise exec -- cargo fmt --all --check` — exit 0
  2. `CARGO_BUILD_WARNINGS=deny CARGO_BUILD_JOBS=4 timeout 600 nice -n 19 /usr/sbin/mise exec -- cargo clippy -p docket-window --all-targets --all-features --locked` — exit 0
  3. `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 timeout 600 nice -n 19 scripts/guard-text.sh` — exit 0 (`text guard ok (1302 tests, 0 expectations)`)
  4. `CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 timeout 600 nice -n 19 /usr/sbin/mise exec -- cargo test -p docket-window --locked far_revs` — exit 0 (`2 passed; 0 failed`)
- Gate output: `check_gate docket-2ht.7: ok`, `gates design/docket-2ht.7: ok`
- Main checkout `docket check`: `"valid": true, "errors": []` (only unrelated pre-existing ticket warnings)
- Child terminals started: none. Scratch windows opened or left open: none.
