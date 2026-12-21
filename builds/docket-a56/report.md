# Report: docket-a56 (Stale focus disables every shell key until something refocuses)

Branch `fix/docket-a56-stale-focus` in `~/dev/utils/docket-stalefocus`.
Merged integration tip `origin/feat/docket-dnc.37.3-split-desk` at `06fdb36c5fd588b92ca3099d0283ae0123025466`.
Commits on branch:
- `5ad13ed3` (`fix(docket-a56): reclaim stale shell focus after unpainted frames`)
- `f371417a` (merge `origin/feat/docket-dnc.37.3-split-desk` at `83f57520`)
- `2ea655ff` (merge `origin/feat/docket-dnc.37.3-split-desk` at `06fdb36c`)
- `6c5c2313` (`fix(docket-a56): forward Tab from ticket tabs and skip pane focus during kit sheet`)

Passing HEAD: `6c5c23137a452cea5de83f43c7d9c602e30d1866`.

## Cause
Confirmed root cause across `gpui 0.3.0` (`Window::draw`, `Window::dispatch_key_event`, `FocusHandle::is_rendered`) and `docket-window`:
- Inactive project tabs (`kit::rail_tab`) call `.focusable()`, which allocates an anonymous element-state `FocusHandle`. Clicking an inactive project tab or its `"needs you"` badge focuses that anonymous handle on `MouseDown`; once `open_repo_badge` or `change_repo` makes that project active, `repo_button` attaches `.track_focus(self.picker.project_focus)`, replacing the anonymous handle in the rendered tree while the old handle stays alive in keyed element state and focused on the window.
- The same failure occurs whenever any other focused element stops being painted (for example, answering a waiting question while its editor is focused, or `prepare_graph` / `prepare_timeline` focusing a pane handle on an empty Graph or empty Timeline view whose render returns early without `track_focus`).
- GPUI's `Window::dispatch_key_event` resolves `self.focus` through `focus_node_id_in_rendered_frame`. When the focused handle is not in `rendered_frame.dispatch_tree`, dispatch falls back to `root_node_id()` above the shell's root div, so every shell key listener (`/`, `Escape`, selection copy, history keys, `Tab`) stops running.
- Because `FocusHandle::is_rendered(window)` inspects `window.rendered_frame` (the previous frame during `Shell::render`), checking during `render` both misses handles that just disappeared in the current frame and would steal focus from newly created editors focused by a click handler before their first paint. Reclaiming after the frame swaps into `rendered_frame` (via `window.defer` in `Shell::monitor`) inspects the finished frame accurately.

## What changed
- `crates/docket-window/src/view.rs`:
  - `Shell::root_keys` always ensures `self.desk_focus` exists and tracks it on the shell root `stack()`, replacing the one-off narrow-pane `rail_decision()` workaround.
  - `Shell::reader_keys` focuses `self.desk_focus` on `"ticket-focus"` / `"document-focus"` transitions instead of overwriting `root.track_focus(...)` with a separate handle.
  - `Shell::monitor` schedules a `window.defer` after each painted frame calling `Shell::reclaim_focus`, which focuses `self.desk_focus` (when `desk_focus.is_rendered(window)`) whenever `window.focused(cx)` is `None` or `!h.is_rendered(window)`. Painted handles (including text editors) are never disturbed.
  - `Shell::prepare_local` returns early before pane focus prep when `#[cfg(test)] crate::input_tests::kit::show_sheet()` replaces `body`, avoiding a redraw bounce in `kit::rail_captures`.
  - Kept `Shell::bind_shortcuts` and `Shell::window_key` from `docket-nm3` untouched.
- `crates/docket-window/src/list/view.rs`:
  - `Shell::prepare_search` hands focus from `desk_focus` to `search.focus` when `List` is visible and neither reading, picker, nor popup is open (matching `prepare_graph` and `prepare_timeline`), so `/` works in `List` after a focused decision editor disappears.
- `crates/docket-window/src/graph.rs` and `crates/docket-window/src/timeline/triage.rs`:
  - Guarded `prepare_graph` and `prepare_timeline` so they only focus `batch.root` / `triage.focus` when `map_keys` / `timeline_view` will actually paint those handles (avoiding stale focus and redraw bounces on empty Graph or empty Timeline views).
- `crates/docket-window/src/view/panes.rs`:
  - Added `.on_key_down(crate::kit::tab_key)` to `ticket_tabs` so the `"Hide decisions"` / `"Show decisions"` tool button (`tab_stop = true`) forwards `Tab` / `Shift-Tab` like `top_bar` and `footer_panel` instead of trapping `Tab` once `desk_focus` is always on the shell root.
- `crates/docket-window/src/input_tests/stale_focus.rs` and `crates/docket-window/src/input_tests.rs`:
  - Added 6 real-window-input tests covering: `/` and `Escape` in `Answered` after a project click, `/` and `Escape` in `List` after a focused question editor disappears, `Ctrl-C`/`Cmd-C` copy and `Escape` clear of selected text with stale focus, `Alt-Left`/`Alt-Right` and `Cmd-[`/`Cmd-]` history keys after clicking `"needs you beta"`, `Tab` movement and painted focus after clicking `"needs you beta"`, and preservation of focus and editing on a painted text editor.
- `crates/docket-window/src/input_tests/list.rs`:
  - Updated `command_window_shortcuts_work_when_the_focused_element_is_gone` (from `docket-nm3`) to focus a never-painted handle before each of `cmd-h`, `cmd-m`, `cmd-q`, `cmd-w` and assert `!h.is_rendered(w)`, since `"needs you beta"` now reclaims focus; this preserves full coverage of `docket-nm3`'s app-wide interceptor.

## Evidence
- **RED (before production edits)**:
  `cargo test -p docket-window --locked stale_focus -- --nocapture` failed on all 5 regression tests:
  - `badge_click_keeps_tab_navigation_working`: `focus after badge click should be painted`
  - `badge_click_keeps_history_keys_working`: `assertion left == right failed: alt-left (left: Some("beta"), right: Some("alpha"))`
  - `stale_focus_keeps_text_selection_copy_and_escape_working`: `assertion left == right failed: ctrl-c (left: Some("unchanged"), right: Some("Read m"))`
  - `stale_editor_focus_in_list_keeps_slash_search_working`: `/ after focused editor disappears should focus List search`
  - `stale_focus_after_project_click_keeps_answered_search_slash_and_escape_working`: `/ after project click should focus the answer search editor`
  - `painted_text_editor_keeps_focus_and_editing`: passed (invariant).
- **GREEN (focused tests after fix)**:
  `cargo test -p docket-window --locked -- input_tests::kit::rail_captures input_tests::kit::rail_close input_tests::stale_focus` -> `8 passed; 0 failed` (3.44s).
  `cargo test -p docket-window --locked -- input_tests::stale_focus input_tests::checkins input_tests::list::command_window_shortcuts_work_when_the_focused_element_is_gone` -> `12 passed; 0 failed` (4.05s).
- **Final gate at HEAD `6c5c23137a452cea5de83f43c7d9c602e30d1866`**:
  Command (from `~/dev/utils/docket`):
  ```sh
  flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-a56 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
  ```
  Output (exit 0, 6m41s):
  ```text
  check_gate docket-a56: ok
  gates fix/docket-a56-stale-focus: ok
  ```
  (`scripts/gate.sh` ran `cargo fmt --all --check`, `CARGO_BUILD_WARNINGS=deny cargo clippy --workspace --all-targets --all-features --locked`, `INSTA_UPDATE=no cargo test --workspace --locked`, `cargo deny --locked check`, `lint_floor.py`, `guard-text.sh`, and the Python unittest suite.)

## Review findings
- **Standards**:
  - Fixed: removed the temporary `[DEBUG-a56]` probe output and replaced a `#[cfg(not(test))] let sheet = false` branch in `prepare_local` with a clean `#[cfg(test)]` early return.
  - Open: none. No new `#[allow]`/`#[expect]`, no lint floor changes, no ticket status edits, comments only explain external GPUI focus-dispatch behavior.
- **Spec**:
  - Verified every listed key (`/`, `Escape`, copy selected text under Control and Command, history keys `Alt-Left`/`Alt-Right` and `Cmd-[`/`Cmd-]`, `Tab`), preserved `docket-nm3`'s window shortcut interceptor, preserved painted text field focus/editing, and introduced no visual changes.
  - Open: none.
- **Risk**:
  - Fixed: `reclaim_focus` triggers `window.refresh()`, which would bounce against any `prepare_*` that focuses an unpainted handle. Caught and fixed three such sites: empty Graph (`graph.rs`), empty Timeline (`timeline/triage.rs`), and the test kit sheet (`view.rs`, which originally hung `kit::rail_captures`).
  - Fixed: making `desk_focus` always present on `root_keys` exposed a pre-existing `Tab` trap on `"Hide decisions"` in `ticket_tabs` (`kit::rail_close`); fixed by adding `.on_key_down(crate::kit::tab_key)` to `ticket_tabs`.
  - Open (low): any future view that focuses a handle during `prepare_*` without painting that handle in the same frame will bounce with `reclaim_focus`; covered by full workspace tests and guarded at every current `prepare_*` site.

## Remaining work
None. Ready for coordinator publication.

## Terminals and scratch windows
No child terminals, pi scratch sessions, or scratch desktop windows were started.
