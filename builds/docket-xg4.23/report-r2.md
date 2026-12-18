# Build report: docket-xg4.23 (Round 2)

**Ticket**: `docket-xg4.23` — Shared styles from the visual system spec  
**Design**: `docket-xg4.23 docket-q-d297b184a5c845f9 b9c12479d6eb798f64844605a8028e16999a76aaaca3fb034c6c69a1b82f0fa0 Ring and slash`  
**Branch / Worktree**: `feat/docket-xg4.23-shared-styles` in `~/dev/utils/docket-sharedstyles`  
**Integration tip merged**: `06fdb36c5fd588b92ca3099d0283ae0123025466` (`origin/feat/docket-dnc.37.3-split-desk`)  
**HEAD**: `0482c83b821da3bff8a75489fc55661b406d0aa2`  
**Scratch sessions**: None (ran in `agy`; zero child/scratch terminals started).  
**Scratch windows**: None remaining (verified via `hyprctl clients -j`; only user PID `590492` on `XDG_RUNTIME_DIR=/run/user/1000`).

---

## What changed

Implemented the owner-approved **Ring and slash** visual system from `docs/specs/visual-system.md` (branch `spec/docket-xg4.15-visual-system`) and `builds/docket-xg4.23/{report.md,design-pack.md}` in shared theme/kit code across all six screens (List, Board, Graph, Reader, Pull requests, All projects):

1. **Three shared button kinds (`crates/docket-window/src/kit.rs`, `theme.rs`, `pulls/view/actions.rs`, `go/reader.rs`, `board.rs`, `list/view.rs`, `pulls/view.rs`, `pulls/images.rs`, `issue_chat.rs`)**
   - **Primary** (`kit::primary`): accent fill with `>= 4.5:1` foreground text via `Theme::on`.
   - **Secondary** (`kit::secondary`, `kit::secondary_with_icon`, `Theme::button`, `Theme::filter`, `kit::Kind::Menu`): unified `t.control_border()` (`>= 3:1` against every fill) across List (`Clear filters`), Board (`Blocked only`, `Show Done`, `Epic map`), Reader (`Chat about this`, `Move to Backlog`, `Approval`), Pull requests (`View N pictures · M pairs`, `Send back`, `Chat about this`, `Refresh`), and chrome (`Projects`, `Set build limit`).
   - **Status** (`kit::status_receipt`, `Theme::pill`): rounded (`rounded_full` for receipts), borderless, non-interactive (`cursor_default()`, no hover/focus/tab stop) for `Approved through epic …`, `Sent back`, `Approved on Local`, and All projects PR status pills (`Ready`, `Sent back`, `Approved`, `Mergeable`, etc.). Deleted unused `button_frame`.

2. **Contrast minimums & active-tab bar (`crates/docket-window/src/theme.rs`, `view.rs`, `view/panes.rs`, `editor.rs`)**
   - Added `Theme::control_border()` computing a border colour clearing `>= 3:1` WCAG contrast against all pane fills (`background`, `surface`, `chrome`, `well`, `inset_fill()`).
   - Tightened `Theme::with_hierarchy()` so `muted` and `closed` clear `>= 4.5:1` across all solid fills and 15% tinted washes (`accent`, status hues, `needs_you`) in dark, light, and low-contrast palettes.
   - Added a crisp 2px active-tab accent bar (`bottom_0().h(px(2.)).bg(rgb(t.accent))`) on active primary and decision tabs without shifting inner hit geometry.

3. **Colour is never alone — Ring and slash (`crates/docket-window/src/theme/widgets.rs`, `board.rs`, `list/view.rs`, `graph.rs`, `graph/breadcrumb.rs`, `graph/paint.rs`, `pulls/view.rs`, `overview.rs`)**
   - Added shared `Theme::state_mark` / `Theme::state_mark_sized` / `Theme::state_mark_colored` rendering **Ring and slash** everywhere ticket status appears:
     - Ready: hollow ring (`○`)
     - Blocked: circle with diagonal slash (`⊘`)
     - Building: spinner (`Icon::Working`)
     - Done / Backlog: small filled dot (`•`)
   - Applied across List status filter pills, List row status pills (`docket-xg4.9`), Board lane headers (`lane_title`), Board cards, Graph nodes, Graph header summary counts, Graph legend, and All projects lanes/cards.
   - Updated Graph blocker edges in `graph/paint.rs` to draw **solid** open blocker edges and **dashed** closed blocker edges (`7px` dash / `5px` gap in integer screen space) with matching solid vs dashed legend swatches.
   - Added explicit rounded Status word pills (`Ready`, `Sent back`, `Approved`, etc.) beside the left colour bar on All projects PR cards.

4. **Two count forms & single separator (`crates/docket-window/src/theme/widgets.rs`, `board.rs`, `list/view.rs`, `overview.rs`, `pulls/view.rs`, `graph/breadcrumb.rs`)**
   - `Theme::waiting_count` / `Theme::waiting_count_zero`: tinted pill only when `count > 0`, muted plain text at `0` (inheriting parent row font size so `Nothing waiting` matches `read …` / `Oldest first`).
   - `Theme::count_bracket`: muted `(N)` for plain totals (`List (7)`, `Done (1)`, lane counts, All projects section totals, Graph summary counts).
   - Standardised inline separators to `" · "`.

5. **One word (`picture` / `pictures`) & one ticket-ID style (`crates/docket-window/src/theme/widgets.rs`, `number.rs`, `number/epic.rs`, `drawer.rs`, `list/view.rs`, `board.rs`, `graph.rs`, `pulls/view.rs`, `pulls/images.rs`, `pulls/design.rs`, `viewer.rs`, `viewer/compare.rs`, `viewer/dock.rs`, `menu/popup.rs`)**
   - Replaced every remaining user-visible `"screenshot"` / `"screenshots"` UI string across `docket-window` with `"picture"` / `"pictures"`, verified by a source-scan regression test.
   - Added shared `Theme::ticket_id`, `Theme::ticket_id_style`, and `Theme::ticket_id_cached` (`12px` mono, `t.accent` when clickable, `t.muted` when non-clickable) across List rows, Board cards, Graph nodes, Reader header (`muted`) and blocker/document links (`accent`), and Pull request ticket references (`muted`).

---

## Evidence

Captured: 06fdb36c5fd588b92ca3099d0283ae0123025466 0482c83b821da3bff8a75489fc55661b406d0aa2

*(Note: `06fdb36c` vs `83f57520` is test-only in `scripts/updater_checks.py` with `git diff --quiet 83f57520 06fdb36c -- crates/` returning 0; Before PNGs were captured at `83f57520` / `06fdb36c`-identical crates, and After + greyscale PNGs were freshly rendered at HEAD `0482c83b821da3bff8a75489fc55661b406d0aa2`.)*

- **Evidence manifest**: `~/dev/utils/docket/builds/docket-xg4.23/evidence/manifest.json` (20 PNGs total, all visually inspected, all 7 Before hashes distinct, every Before ≠ After, exact 7 approved changes matching `docket-q-d297b184a5c845f9` `design_options['Ring and slash']`):
  1. `docket-xg4.23/all-projects-1198-dark` — `all-projects-1198-dark-before.png` / `all-projects-1198-dark-after.png` (+ extra `all-projects-grey.png`)
  2. `docket-xg4.23/board-reader-1198-dark` — `board-reader-1198-dark-before.png` / `board-reader-1198-dark-after.png` (+ extras `board-grey.png`, `reader-658-dark-before.png`, `reader-658-dark-after.png`)
  3. `docket-xg4.23/graph-pulls-1198-light` — `graph-pulls-1198-light-before.png` / `graph-pulls-1198-light-after.png`
  4. `docket-xg4.23/list-658-light` — `list-658-light-before.png` / `list-658-light-after.png`
  5. `docket-xg4.23/list-pulls-1198-dark` — `list-pulls-1198-dark-before.png` / `list-pulls-1198-dark-after.png`
  6. `docket-xg4.23/shapes-graph-1198-dark` — `shapes-graph-1198-dark-before.png` / `shapes-graph-1198-dark-after.png` (+ extra `graph-grey.png`)
  7. `docket-xg4.23/shapes-list-1198-dark` — `shapes-list-1198-dark-before.png` / `shapes-list-1198-dark-after.png` (+ extra `list-grey.png`)
- **Visual checks confirmed on rendered PNGs**:
  - Wide (`1198px`) and narrow (`658px`), dark and light themes: zero text clipping, zero overlap (including with PR #350's scroll edge cue and PR #353's `Check-ins: 0 enrolled` / `0 enrolled` footer button).
  - Greyscale captures (`list-grey.png`, `board-grey.png`, `graph-grey.png`, `all-projects-grey.png`): Ready (`○`), Blocked (`⊘`), Building (spinner), Done (`•`), solid open vs dashed closed Graph edges, Secondary button borders vs borderless rounded Status pills, and All projects PR status pills are all distinguishable without hue.
- **TDD & rendered input tests**:
  - Added `crates/docket-window/src/input_tests/visual_system.rs` exercising real GPUI rendering and pixel/ink assertions across Board, List, Reader, Graph, Pull requests, and All projects, plus greyscale pixel-differentiation and source-level `"picture"`/count-format guards.
  - Added unit tests in `crates/docket-window/src/theme.rs` (contrast floors across dark, light, high-contrast, and Catppuccin Latte palettes) and `crates/docket-window/src/kit.rs` (`status_receipt`, `waiting_count`, `count_bracket`).

---

## Review findings

Reviewed diff against `20a275bb2f500a0759ac8e7eacf4417d186e349e` on Standards, Spec, and Risk axes:

- **Standards**:
  - *Fixed* (`a2382d37`): unified duplicated status-shape rendering in `board.rs::lane_title`, consolidated ticket-ID formatting onto `Theme::ticket_id_style`, and added explicit unit tests for `waiting_count` / `count_bracket`.
  - *Fixed* (`1e29fa94`): moved `visual_system_fixture` from `pulls/tests/buttons.rs` to `pulls/tests.rs` so `docket-core`'s `host_protocol_stays_in_forge` boundary test passes and extracted `visual_system_pull` to stay under `clippy::too_many_lines`.
  - *Fixed* (`0482c83b`): removed `.text_xs()` from `Theme::waiting_count_zero` so `"Nothing waiting"` inherits the `waiting_header` row font size (`14px`) as verified by `input_tests::zero_waiting::*`.
  - *Open*: None. Zero `#[allow]`, zero new `#[expect]` (`text guard ok (1218 tests, 0 expectations)`).
- **Spec**:
  - *Fixed*: integrated cleanly with concurrent integration-branch changes (`docket-xg4.9` List status pills carry Ring and slash shapes; `docket-xg4.4` clickable `document-ticket` uses accent mono while non-clickable `reader-number` uses muted mono; `docket-xg4.3` `waiting_header` uses `waiting_count` / `waiting_count_zero`; `docket-xg4.7` removed dead `button_frame`; `docket-xg4.6` `secondary_with_icon` inherits `t.control_border()`).
  - *Open*: None.
- **Risk**:
  - No persistence, wire-format, public CLI API, or shared-config schema changes. All changes are confined to `docket-window` presentation, shared theme/kit helpers, and tests.
  - *Open*: None.

---

## Remaining work

None.

---

## Commits

- `e1bbd807` — `feat(docket-xg4.23): apply shared visual system with Ring and slash status marks`
- `a2382d37` — `refactor(docket-xg4.23): unify lane_title shapes, ticket_id helper, and waiting_count tests`
- `d838a801` — `chore(docket-xg4.23): merge origin/feat/docket-dnc.37.3-split-desk (c3af265c)`
- `1ac1e1d9` — `test(docket-xg4.23): make shapes-list-1198-dark capture full-width for distinct Before pair`
- `1e29fa94` — `chore(docket-xg4.23): merge origin/feat/docket-dnc.37.3-split-desk (67668606) and fix forge_boundary`
- `bd5943e2` — `chore(docket-xg4.23): merge origin/feat/docket-dnc.37.3-split-desk (83f57520)`
- `eaa503d0` — `chore(docket-xg4.23): merge origin/feat/docket-dnc.37.3-split-desk (06fdb36c)`
- `0482c83b` — `fix(docket-xg4.23): let waiting_count_zero inherit parent font size`

---

## Final gate

- **Command**:
  ```sh
  (cd "~/dev/utils/docket" && flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-xg4.23 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh')
  ```
- **Passing HEAD**: `0482c83b821da3bff8a75489fc55661b406d0aa2` (base `06fdb36c5fd588b92ca3099d0283ae0123025466`)
- **Output**:
  ```text
  check_gate docket-xg4.23: ok
  gates feat/docket-xg4.23-shared-styles: ok
  ```
- **Receipt**: `~/dev/utils/docket/builds/docket-xg4.23/gates.json` (`exit: 0`, recorded at `2026-12-18T16:29:50.595597+00:00`).

---

## Try it

- **Preview**: None (desktop GPUI window app; `Browser checks: None` in brief).
- **Verify locally**: From `~/dev/utils/docket-sharedstyles`, run `command /usr/sbin/mise exec -- cargo test -p docket-window --locked -- visual_system` to run the rendered assertions, or inspect the 20 rendered PNGs in `~/dev/utils/docket/builds/docket-xg4.23/evidence/`.
