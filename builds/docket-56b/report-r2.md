# Report: docket-56b (Build — Full edit)

## What changed

Implemented the owner's pick **Full edit** (`docket-q-e9c565608e7e92c7`) for right-click context menus in all editable text fields (`Editor`) in the Docket window:

- **Platform shortcut hints from `BINDINGS`** (`crates/docket-platform/src/desktop/shortcuts.rs`, `crates/docket-platform/src/desktop.rs`):
  - Added `docket_platform::shortcut_hint(cx, action)` reading directly from the existing `BINDINGS` table via `KeyMap::current(cx)` (`Ctrl+X/C/V/A` on Linux/Control, `⌘X/C/V/A` on macOS/Command; no second shortcut list).
  - Updated `Action::shortcut` in `crates/docket-window/src/menu/popup.rs` (including existing `CopySelection`) to read hints from `shortcut_hint`.
- **Full edit menu model and state machine** (`crates/docket-window/src/menu.rs`, `crates/docket-window/src/menu/popup.rs`, `crates/docket-window/src/kit.rs`, `crates/docket-window/src/theme/widgets.rs`, `crates/docket-window/src/assets/`):
  - Added `Target::Editor { has_selection, has_clipboard, has_text }`, `Item { action, enabled }`, and actions `Cut`, `Copy`, `Paste`, `SelectAll` (with a hairline divider before `Select All` and Lucide `scissors.svg` / `clipboard.svg` icons registered in `NOTICES`).
  - Added `OpenDisabled` state, `ShowDisabled` event, and `NoEnabledItem` refusal to `docket_fsm::machine!` in `menu.rs` so menus whose rows are all disabled stay open and refuse `Move`/`Activate` strictly inside `step`.
  - Highlighting on open, `Up`/`Down`, and pointer hover skip disabled rows; clicking or pressing `Enter` on disabled rows does nothing and leaves the menu open.
  - Shared `menu_row_view` in `kit.rs` powers both `menu_row` and `menu_row_disabled` (`opacity(0.45)`, `cursor_default()`, no accent highlight).
- **Editor hit-testing, precedence, actions, and snapshots** (`crates/docket-window/src/editor.rs`, `crates/docket-window/src/questions.rs`, `crates/docket-window/src/view.rs`, `crates/docket-window/src/machines/view.rs`, `crates/docket-window/src/pulls/view.rs`):
  - `Editor` registers painted visible bounds per window in `EditorSpots` (cleared each frame in `Popup::frame`). `Shell::menu_press` gives `Subject::Editor` highest precedence over read-only selections and enclosing card spots (fixing card evidence leak when right-clicking an answer box).
  - `Editor` exposes `has_selection`, `has_text`, `select_all`, `copy_selection`, `cut_selection`, and `paste_clipboard` (inserts at caret or replaces selection without clearing selection on empty clipboard). Right-click preserves focus and cursor/selection; invoking an action on an unfocused editor focuses it.
  - Enabled editor context menus on remote machine screens and inside the Add Machine form (`view.rs`, `machines/view.rs`), while keeping non-editor remote right-clicks quiet, guarding against the remote design lightbox (`viewing_design`), and dismissing open menus in `Shell::switch`.
  - Snapshotted answer-box editor text, selection, and focus state into `Inbox::editor_snapshots` so offscreen `Request::Shot` captures preserve focus rings, carets, and selections.
- **Tests** (`crates/docket-window/src/input_tests/menu/editor.rs`, `crates/docket-window/src/menu.rs`, `crates/docket-platform/src/desktop/shortcuts.rs`):
  - Real GPUI input tests covering enabled/disabled states, focus/cursor preservation, Paste at caret & replacing selection, Cut/Copy clipboard behavior, Select All, click-outside & Escape dismissal, keyboard activation (`Enter`, `Shift+F10`), unfocused-editor right-click Paste, platform modifier hints (`Control` vs `Command`), Add Machine form Escape isolation, remote machine editor menu + non-editor silence, and every editable field kind (answer box, step reason & result, backlog park reason, ticket list search, answered search, machine add form, remote answer box).

## Evidence

- Evidence folder: `~/dev/utils/docket/builds/docket-56b/evidence/`
- Manifest: `~/dev/utils/docket/builds/docket-56b/evidence/manifest.json` (7 before/after pairs via `Request::Shot`, made-up data, each with its own distinct Before, matching the approved Full edit design):
  - `docket-56b/ready-dark-1198`: `ready-dark-1198-before.png` -> `ready-dark-1198-after.png`
  - `docket-56b/ready-light-1198`: `ready-light-1198-before.png` -> `ready-light-1198-after.png`
  - `docket-56b/ready-dark-658`: `ready-dark-658-before.png` -> `ready-dark-658-after.png`
  - `docket-56b/empty-dark-1198`: `empty-dark-1198-before.png` -> `empty-dark-1198-after.png`
  - `docket-56b/empty-light-658`: `empty-light-658-before.png` -> `empty-light-658-after.png`
  - `docket-56b/selected-dark-1198`: `selected-dark-1198-before.png` -> `selected-dark-1198-after.png`
  - `docket-56b/selected-light-658`: `selected-light-658-before.png` -> `selected-light-658-after.png`
- Visually inspected rendered captures (dark/light, 1198/658, ready/empty/selected): caret/selection and blue focus ring remain visible behind the Rail kit popup; disabled rows render dimmed without accent wash; first enabled row is highlighted; no parent card evidence leaks.

Captured: 20a275bb2f500a0759ac8e7eacf4417d186e349e f38b5c580386e3f9f2d1a4a014440cc984716b3d

## Review findings

Reviewed `d879aed5fb2f7ae08399906fb5b13a1db044e869..HEAD` sequentially across Standards, Spec, and Risk:

### Standards
- **Fixed (Important)**: `crates/docket-window/src/menu.rs` previously short-circuited `Input::Activate` with an early `return None` before `step(state, event)` when all rows were disabled (`at == None`), deciding a transition outside the `docket_fsm::machine!` table. Fixed by declaring `OpenDisabled`, `ShowDisabled`, and `Refused::NoEnabledItem` in `menu.rs`'s machine, routing every input through `step`, simplifying `next_enabled`/`prev_enabled`, and asserting the refusals in `only_open_activation_can_invoke`.
- **Fixed (Minor)**: Deduplicated enabled/disabled row layout into `menu_row_view` in `crates/docket-window/src/kit.rs` and unified row construction in `crates/docket-window/src/menu/popup.rs`.
- **Open**: None.
- **Declined to judge**: `cargo fmt`, `cargo clippy`, `cargo deny`, and `guard-text.sh` rules (enforced by `scripts/gate.sh`); `Editor::snapshot_focused` (data-only snapshot fidelity flag with no state transitions).

### Spec (`docket-56b`, `docket-q-e9c565608e7e92c7`)
- **Fixed (Important)**: `Shell::switch` (`crates/docket-window/src/machines/view.rs`) did not dismiss `self.popup` when switching between Local and Remote machines; added `self.popup.dismiss()`.
- **Fixed (Important)**: Added `self.machines.viewing_design().is_none()` guards in `menu/popup.rs` alongside `self.viewer.is_none()` so remote design lightboxes cannot be punctured by editor menus.
- **Fixed (Important)**: Added GPUI input test coverage (`editor_menu_click_outside_keyboard_unfocused_and_remote_machine`, plus Add Machine form Escape isolation) covering click-outside dismissal, keyboard `Enter`/`Shift+F10`, unfocused editor Paste, and remote machine editor menus.
- **Fixed (Important)**: Pinned explicit appearance (`.pinned()`) in `editor_menu_full_edit_captures` after merging `docket-lqi.32` (`1d11ada3`) so headless macOS captures preserve Dark/Light themes.
- **Open**: None. All editable field kinds (`Editor` is the sole `EntityInputHandler` across `crates/`), enabled/disabled rules, shortcut hints, and leave-alones hold.

### Risk
- **What it does**: Registers painted `Editor` bounds per window in `EditorSpots`, routes remote-screen right-clicks on editors to `Shell::menu_press`/`context_menu`, runs `menu_key` ahead of `machine_form_focused`, and exposes `docket_platform::shortcut_hint`.
- **Safety fact (Proof level 4 — tested in running GPUI code)**: Enabling `menu_press`/`menu_scroll`/`validate_menu`/`context_menu` on remote screens cannot expose local menu targets or swallow non-menu clicks because `menu_press` resolves only `EditorSpots` when `remote == true` and returns `false` when closed outside editors, while `menu_scroll` returns `false` when closed. Proven by `editor_menu_click_outside_keyboard_unfocused_and_remote_machine` (right-click outside remote editor opens nothing; right-click inside remote editor pastes; click outside on `Local machine` dismisses without switching, then second click switches back to Local) plus full workspace `scripts/gate.sh`.
- **Confirmed risks**: None open.
- **Cleared risks**:
  - `docket-nm3` parallel shortcut changes: `shortcut_hint` reads directly from `BINDINGS` and does not conflict with `6424850b`.
  - Platform boundary: `crates/docket-platform/tests/boundary.rs` passes unchanged.
  - Text guard & lint floor: 0 expectations, all lints/warnings denied and passing.

## Remaining work

None. Ready for coordinator publication.

## Commits

Branch: `feat/docket-56b-edit-menu` (worktree `~/dev/utils/docket-pastemenu`)
- `ad210c9cb239b2ee89829be5dd29210f59575c54` — `feat(docket-56b): add platform shortcut hints from BINDINGS`
- `5324dd8000eaf23ccb03fa8fd919f9c90e27dc86` — `feat(docket-56b): add Full edit right-click menu for editable text fields`
- `9c50926ac2d20b9d69c8183aeee40bc24f7f2715` — `fix(docket-56b): model OpenDisabled in menu FSM and tighten remote/test coverage`
- `5b07528e6055179c5c452a6d98b9a5bd95afc4f4` — `Merge remote-tracking branch 'origin/feat/docket-dnc.37.3-split-desk' into feat/docket-56b-edit-menu`
- `2eeb619b78230e82599862abbf11179a28311a20` — `test(docket-56b): pin explicit appearance in editor menu capture test`
- `60142c2571a421251b77615fdce363fb5b6cacc7` — `Merge remote-tracking branch 'origin/feat/docket-dnc.37.3-split-desk' into feat/docket-56b-edit-menu` (6424850b)
- `5687d95d3a1a9cf77d5ccbad6239cead7e46f66a` — `Merge remote-tracking branch 'origin/feat/docket-dnc.37.3-split-desk' into feat/docket-56b-edit-menu` (54adad05)
- `f38b5c580386e3f9f2d1a4a014440cc984716b3d` — `Merge remote-tracking branch 'origin/feat/docket-dnc.37.3-split-desk' into feat/docket-56b-edit-menu` (20a275bb; final passing HEAD)

## Final gate output

Command run from `~/dev/utils/docket`:
```sh
flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-56b --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Output:
```text
check_gate docket-56b: ok
gates feat/docket-56b-edit-menu: ok
```

Recorded in `~/dev/utils/docket/builds/docket-56b/gates.json`:
- `base`: `20a275bb2f500a0759ac8e7eacf4417d186e349e`
- `tip`: `f38b5c580386e3f9f2d1a4a014440cc984716b3d`
- `command`: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` (`exit: 0`)

Child terminals started: none. Scratch windows opened: none.

## Try it

Browser checks: none (native GPUI desktop app; no devserve preview or walkthrough). To try locally from this branch: run `cargo run -- ui` in `~/dev/utils/docket-pastemenu`, copy text to the clipboard, right-click inside any editable text field (answer box, step reason/result, backlog park reason, search box, or Add Machine form), and test Cut, Copy, Paste, and Select All with and without a selection or clipboard contents.
