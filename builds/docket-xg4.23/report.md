# Report: docket-xg4.23 (Design round: mockups only)

## What changed
- Added a throwaway `#[cfg(test)]` visual-system mockup harness and contrast test on `design/docket-xg4.23` (`crates/docket-window/src/theme.rs`, `crates/docket-window/src/theme/widgets.rs`, `crates/docket-window/src/kit.rs`, `crates/docket-window/src/editor.rs`, `crates/docket-window/src/view.rs`, `crates/docket-window/src/view/panes.rs`, `crates/docket-window/src/overview.rs`, `crates/docket-window/src/board.rs`, `crates/docket-window/src/list/view.rs`, `crates/docket-window/src/graph.rs`, `crates/docket-window/src/graph/breadcrumb.rs`, `crates/docket-window/src/graph/paint.rs`, `crates/docket-window/src/drawer.rs`, `crates/docket-window/src/go/reader.rs`, `crates/docket-window/src/issue_chat.rs`, `crates/docket-window/src/pulls/images.rs`, `crates/docket-window/src/pulls/view.rs`, `crates/docket-window/src/pulls/view/actions.rs`, `crates/docket-window/src/pulls/tests/buttons.rs`, `crates/docket-window/src/input_tests.rs`, `crates/docket-window/src/input_tests/visual_system_mockup.rs`) to render whole-window `Request::Shot` captures across all six screens with realistic fictional `harbor` and `beacon` repos.
- Wrote the design pack with skip tests, `ui-patterns` states/copy, and visual `ux-critique` findings at `~/dev/utils/docket/builds/docket-xg4.23/design-pack.md`.
- No product code is kept from this round (`visual_system_active()` compiles to constant `false` in non-test builds; non-test builds compile with zero warnings).

## Evidence
- Worktree capture folder: `~/dev/utils/docket-sharedstyles/.pi/design/docket-xg4.23`
- Design pack: `~/dev/utils/docket/builds/docket-xg4.23/design-pack.md`
- Published `pr-assets` commit: `ac24f54d341d89eafeadff0d3de7eeaa46d4b000` (all 24 published blobs verified byte-for-byte against the local PNGs via SHA-256)
- Capture details: real headless GPUI whole-window `Request::Shot` with `capture_motion` set and restored, 1× scale, `1198×920` and `658×920`, dark and light themes, plus perceptual luminance greyscale copies generated directly from the rendered PNGs. Visually inspected all 24 PNGs at full size: zero overlap, zero clipping, and fixed Graph node ticket-ID truncation and selected Board card contrast before publishing.

### Option → change mapping

#### Shared-style before / after pairs (the five owner-approved rules from `docs/specs/visual-system.md`, using Option A `ring-slash` for `after`)
- **`list-pulls-1198-dark` (`before.png` → `after.png`)**: Split 1198 dark showing **List** + **Pull requests**. Shows `List (7)` bracketed total, `>= 3:1` search input and button borders, `2px` blue active tab marker, shaped status marks on List rows and status filter pills, `12px` mono accent ticket IDs on List rows and muted mono `→ harb-1.2` on PR cards, `1 waiting · read 1s ago` tinted pill + middot separator, `View 4 pictures · 2 pairs` as an un-underlined Secondary button, `Chat about this` as a Secondary button, Primary `Approve on Local`, visible borders on disabled buttons, and non-interactive rounded Status pills for `Sent back` (and `Approved on Local`).
- **`board-reader-1198-dark` (`before.png` → `after.png`)**: Split 1198 dark showing **Board** + **Ticket reader**. Shows shaped lane headers (`Blocked (2)`, `Ready (2)`, `Building (1)`) and shaped Board card marks, `Done (1)`, bordered filter buttons, high-contrast selected card (`t.wash(t.accent, 15)`), muted `12px` mono header ID (`harb-1.4`) in the Ticket reader, `12px` mono accent IDs on `Waiting on` / `Unblocks` rows, rounded non-interactive Status pill (`✓ Approved through epic harb-1`), and unified Secondary footer buttons (`Chat about this`, `Move to Backlog`, `Approval v`).
- **`graph-pulls-1198-light` (`before.png` → `after.png`)**: Split 1198 **light** showing **Graph** + **Pull requests**. Shows solid open-blocker edges vs dashed closed-blocker edges (`7px` dash / `5px` gap) in canvas and legend, shaped Graph node marks/toolbar/legend, non-truncating `12px` mono accent ticket IDs on nodes, and light-theme `>= 4.5:1` text + `>= 3:1` control borders and active tab bar.
- **`all-projects-1198-dark` (`before.png` → `after.png`)**: Split 1198 dark showing **All projects** grouped Board (`beacon (2)`, `harbor (6)`) + combined Pull requests with `2 waiting · Oldest first` tinted pill and explicit right-aligned Status word pills (`Ready`, `Sent back`, `✓ Approved`) beside each PR card's colour bar.
- **`list-658-light` (`before.png` → `after.png`)**: Narrow 658 **light** showing **List** with `2px` active tab bar on `Tickets` and `List`, crisp input/button borders, shaped status filter strip, `List (7)`, and mono accent ticket IDs.
- **`reader-658-dark` (`before.png` → `after.png`)**: Narrow 658 **dark** showing **Ticket reader** with muted mono header ID, mono accent relationship IDs, and single-row footer pairing the Status pill with three consistent Secondary buttons.

#### Open decision: Blocked & Ready shape options + greyscale verification
- **Option A — `ring-slash`** (`shapes-list-1198-dark/ring-slash{,-grey}.png`, `shapes-graph-1198-dark/ring-slash{,-grey}.png`, `greyscale-1198-dark/{board,all-projects}.png`):
  - Ready: hollow ring (`○`) · Blocked: circle-slash (`⊘`) · Building: spinner (`Icon::Working`) · Done: small filled dot (`•`).
- **Option B — `dot-diamond`** (`shapes-list-1198-dark/dot-diamond{,-grey}.png`, `shapes-graph-1198-dark/dot-diamond.png`):
  - Ready: filled circle (`●`) · Blocked: filled diamond (`◆`) · Building: spinner · Done: small hollow ring (`○`).
- **Option C — `play-stop`** (`shapes-list-1198-dark/play-stop{,-grey}.png`, `shapes-graph-1198-dark/play-stop.png`):
  - Ready: filled play triangle (`▶`) · Blocked: filled rounded square (`■`) · Building: spinner · Done: small filled dot (`•`).
- **Greyscale proof across all four spec screens**: `shapes-list-1198-dark/{ring-slash,dot-diamond,play-stop}-grey.png` (List), `shapes-graph-1198-dark/ring-slash-grey.png` (Graph: Blocked vs Ready shapes and solid open vs dashed closed blockers), `greyscale-1198-dark/board.png` (Board), and `greyscale-1198-dark/all-projects.png` (All projects).

### Pinned captures (24 images, evidence order)

Image: https://github.com/rpmessner/docket/blob/ac24f54d341d89eafeadff0d3de7eeaa46d4b000/docket-xg4.23/list-pulls-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ac24f54d341d89eafeadff0d3de7eeaa46d4b000/docket-xg4.23/list-pulls-1198-dark/after.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ac24f54d341d89eafeadff0d3de7eeaa46d4b000/docket-xg4.23/board-reader-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ac24f54d341d89eafeadff0d3de7eeaa46d4b000/docket-xg4.23/board-reader-1198-dark/after.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ac24f54d341d89eafeadff0d3de7eeaa46d4b000/docket-xg4.23/graph-pulls-1198-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ac24f54d341d89eafeadff0d3de7eeaa46d4b000/docket-xg4.23/graph-pulls-1198-light/after.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ac24f54d341d89eafeadff0d3de7eeaa46d4b000/docket-xg4.23/all-projects-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ac24f54d341d89eafeadff0d3de7eeaa46d4b000/docket-xg4.23/all-projects-1198-dark/after.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ac24f54d341d89eafeadff0d3de7eeaa46d4b000/docket-xg4.23/list-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ac24f54d341d89eafeadff0d3de7eeaa46d4b000/docket-xg4.23/list-658-light/after.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ac24f54d341d89eafeadff0d3de7eeaa46d4b000/docket-xg4.23/reader-658-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ac24f54d341d89eafeadff0d3de7eeaa46d4b000/docket-xg4.23/reader-658-dark/after.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ac24f54d341d89eafeadff0d3de7eeaa46d4b000/docket-xg4.23/shapes-list-1198-dark/ring-slash.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ac24f54d341d89eafeadff0d3de7eeaa46d4b000/docket-xg4.23/shapes-list-1198-dark/ring-slash-grey.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ac24f54d341d89eafeadff0d3de7eeaa46d4b000/docket-xg4.23/shapes-list-1198-dark/dot-diamond.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ac24f54d341d89eafeadff0d3de7eeaa46d4b000/docket-xg4.23/shapes-list-1198-dark/dot-diamond-grey.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ac24f54d341d89eafeadff0d3de7eeaa46d4b000/docket-xg4.23/shapes-list-1198-dark/play-stop.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ac24f54d341d89eafeadff0d3de7eeaa46d4b000/docket-xg4.23/shapes-list-1198-dark/play-stop-grey.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ac24f54d341d89eafeadff0d3de7eeaa46d4b000/docket-xg4.23/shapes-graph-1198-dark/ring-slash.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ac24f54d341d89eafeadff0d3de7eeaa46d4b000/docket-xg4.23/shapes-graph-1198-dark/dot-diamond.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ac24f54d341d89eafeadff0d3de7eeaa46d4b000/docket-xg4.23/shapes-graph-1198-dark/play-stop.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ac24f54d341d89eafeadff0d3de7eeaa46d4b000/docket-xg4.23/shapes-graph-1198-dark/ring-slash-grey.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ac24f54d341d89eafeadff0d3de7eeaa46d4b000/docket-xg4.23/greyscale-1198-dark/board.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ac24f54d341d89eafeadff0d3de7eeaa46d4b000/docket-xg4.23/greyscale-1198-dark/all-projects.png?raw=true

## Recommendation
Recommend **Option A (`ring-slash`: `○` Ready / `⊘` Blocked / spinner Building / `•` Done)** alongside the pictured shared-style system:
- Strongest zero-colour semantics: `⊘` universally means blocked/stopped, `○` reads as open/ready to pick up, `Icon::Working` reads as in progress, and `•` reads as settled/done.
- Zero collision with `✓` (reserved for `Approved`) and zero false button affordance (unlike `▶`).
- Stays clean and distinct in greyscale across List rows, status filter pills, Board lane headers/cards, Graph nodes/toolbar/legend, and All projects.

Alternatives:
- Pick **Option B (`dot-diamond`: `●` Ready / `◆` Blocked / spinner Building / `○` Done)** if you prefer keeping a filled dot for Ready and want a heavier solid silhouette (`◆`) for Blocked at small Graph zoom levels.
- Pick **Option C (`play-stop`: `▶` Ready / `■` Blocked / spinner Building / `•` Done)** if you want maximum geometric contrast between Ready and Blocked and are comfortable with a `▶` glyph next to ticket rows.

## Review findings (against `f6b8c4e641655e3f460219efac7112562e2883a9`)
- **Standards**: No issues. `cargo fmt --all --check`, `git diff --check`, `scripts/lint_floor.py` (68 entries, 6 crates), and `scripts/guard-text.sh` (1140 tests, 0 expectations) all pass; `cargo check -p docket-window --locked` compiles with zero warnings; no `#[allow]` or new `#[expect]` attributes; dashed Graph edge math uses integer-only screen-space arithmetic; prototype mode is gated under `#[cfg(test)]` with thread-local `MOCKUP_MODE` and an RAII `ModeGuard`.
- **Spec (`docket-xg4.23` / `docs/specs/visual-system.md`)**: No blocking issues for the mockup round. All five owner-approved rules are pictured before and after across List, Board, Graph, Ticket reader, Pull requests, and All projects (1198 and 658, dark and light); three Blocked/Ready shape options are pictured in colour and greyscale; greyscale copies cover List, Board, Graph, and All projects; theme contrast minimums (`>= 4.5:1` text on every fill, `>= 3:1` control borders and selected tab marker) are verified across default dark, default light, and two low-contrast custom themes. Implementation-round note: remaining uncaptured `"screenshot"` strings in `viewer/dock.rs`, `viewer/compare.rs`, `viewer.rs`, `menu/popup.rs`, and `pulls/design.rs` will be updated alongside the acceptance text-search test when building the chosen option.
- **Risk**: No issues. No persistence, wire format, public API, shared config, or concurrency changes. Thread-local `MOCKUP_MODE` prevents parallel-test interference (`27 passed; 0 failed` across `theme::tests`, `input_tests::colours`, `input_tests::pull_buttons`, and `input_tests::visual_system_mockup`). No scratch windows or child terminals were started.

## Remaining work
- Owner approves the pictured shared-style system and picks between Option A (`ring-slash`), Option B (`dot-diamond`), and Option C (`play-stop`).
- Implementation round applies the shared styles and chosen Blocked/Ready shapes on a clean branch from the latest integration tip, replaces remaining `"screenshot"` UI strings across viewer/menu modules, adds all spec acceptance tests (control helper / non-focusable Status pill checks, theme contrast tests, string search for `"screenshots"` and stray count formats), and runs the full Rust gate.

## Commit
- `dddcf045aa054677a3633eecc2ebf2ee8dbbf426` on `design/docket-xg4.23` (`design(docket-xg4.23): add throwaway mockup harness for shared visual system`)

## Final gate
No full gate in this mockup-only round. Recorded focused gates at passing HEAD `dddcf045aa054677a3633eecc2ebf2ee8dbbf426` via `closeout.py gate`:
- `/usr/sbin/mise exec -- cargo fmt --all --check` — pass
- `python3 scripts/lint_floor.py guard/lints.floor.toml Cargo.toml` — pass (`lint floor ok (68 entries, 6 crates)`)
- `flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 /usr/sbin/mise exec -- cargo test -p docket-window --locked --lib input_tests::visual_system_mockup` — pass (`2 passed; 0 failed`)
- `flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 /usr/sbin/mise exec -- cargo test -p docket-window --locked --lib -- theme::tests input_tests::colours input_tests::pull_buttons` — pass (`25 passed; 0 failed`)
- `closeout.py gate` output:
  - `check_gate docket-xg4.23: ok`
  - `gates design/docket-xg4.23: ok`
