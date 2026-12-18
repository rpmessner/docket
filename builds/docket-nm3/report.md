# Report: docket-nm3 (macOS: Cmd-Q and other common shortcuts do nothing)

Branch `fix/docket-nm3-mac-shortcuts` in `~/dev/utils/docket-macshortcuts`.
Commits from base 7c5c9450: `30354aab` (pi build), `72371179` (this session, reworks it). The final head is 72371179 and the gate passes there.

## Cause
The cause is GPUI's dispatch path, not the Mac menu. I read the pinned gpui 0.3.0 and gpui_platform_macos 0.3.0 sources. AppKit's `performKeyEquivalent:` passes Command keys to `handle_key_event(…, key_equivalent=true)`, which calls the window's `dispatch_event`. That is the same path Linux uses, and no menu or action is needed. `Window::dispatch_key_event` then sends the key only along the dispatch path of the focused handle. If that handle was not painted in the last frame, `focus_node_id_in_rendered_frame` falls back to `root_node_id()`. The path then holds only the window's root view node, which sits above the shell's root div. So `window_key`, and every other shell key listener, never runs.

I reproduced this on Linux at the base commit using the Command key map. In a random walk over the window's click targets, Cmd-Q went unhandled in many states while focus was still set. The smallest repro is a click on a project's "needs you" badge (`open_repo_badge`): after it, the focused handle reports `is_rendered == false` and `window_key` is never called. The remote-machine screen (`machine_screen`) never attaches `window_key` at all. Linux shows no symptom because only the Command map binds Close and Quit. The pi build's theory ("nothing focused") pointed the right way, but its test focused a detached handle by hand. The new test uses the real user path.

## What changed (net from base)
- `docket-platform/src/desktop/shortcuts.rs` is still the one table. It gains `Shortcut::Hide` (Cmd-H), `Shortcut::Minimize` (Cmd-M) and `Shortcut::is_window()`. Unit asserts cover Cmd-H and Cmd-M under the Command map, and that they do nothing under the Control map.
- `docket-window/src/view.rs`:
  - `Shell::bind_shortcuts(cx)` registers `cx.intercept_keystrokes`. Close, Quit, Hide and Minimize from the table now run before focus-path dispatch.
  - `WindowOps` is a small global of fn pointers that defaults to the real `remove_window`, `quit`, `hide` and `minimize_window`. Tests override it because the test platform ignores quit and leaves hide and minimize `unimplemented!()`.
  - `window_key` now only swallows window shortcuts. GPUI still calls the first listener on the path after an interceptor stops propagation (see `dispatch_key_down_up_event`).
- `docket-window/src/lib.rs`: `run_on` calls `Shell::bind_shortcuts(cx)` at app start.
- Tests (`input_tests/list.rs`):
  - `command_window_shortcuts_work_when_the_focused_element_is_gone` clicks "needs you beta" and first asserts that the focused handle is unpainted. Then Cmd-H, Cmd-M, Cmd-Q and Cmd-W are each handled and run their op once, and the window closes. It fails without the interceptor, which I checked by commenting out the bind.
  - `control_keys_do_not_close_or_quit`: Ctrl-Q, Ctrl-W, Ctrl-H and Ctrl-M are not handled and the window stays open (Linux unchanged).
- I removed from the pi commit:
  - The editor.rs refactor: it changed no behaviour, so it was aimless.
  - The Command-only `observe_keystrokes` path for selection copy and history, along with `history_action`, `copy_selection_action`, `Machines::add_open` and the `Form::open` visibility change. These are outside the ticket and copied `history_key` and `text_key` conditions into a second path that could drift.
- No app menu was added, so nothing new shows in the Mac menu bar (Design: None holds).

## Evidence
- Probe at base, before the fix: Cmd-Q went unhandled while focus was set, in many states (for example after "needs you beta"), and the instrumented `window_key` was not called. The probe was temporary and has been deleted.
- Focused tests: the 9 `command_*` / `control_keys` tests pass, including the existing Command editing round-trip, history, remote-machine and close/quit-from-search tests.
- Final gate at HEAD 7237117996f039381d42269b4722dd87fa9db991, run from the main checkout under the shared gate lock:
  `python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nm3 --gate "nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh"`
  Output: `check_gate docket-nm3: ok` / `gates fix/docket-nm3-mac-shortcuts: ok` (exit 0). `scripts/gate.sh` covers fmt, clippy with warnings denied, workspace tests, cargo deny, lint floor, text guard, and the Python tests including `scripts/mac`.
- The Mac compile could not be checked here. `cargo check --target aarch64-apple-darwin -p docket-window` stops in `gpui_platform_apple` because `shaders.metallib` needs Xcode's metal toolchain. `scripts/mac/check.sh`'s compile step does not run on Linux. The diff has no target-specific code: `App::hide` and `Window::minimize_window` compile on Linux.

## Review
- **Standards:**
  - Fixed: I reverted the no-op editor refactor and dropped a duplicate unit test.
  - Fixed: I removed the parallel copy/history observer, which duplicated key handling.
  - Open (minor): `WindowOps` is a test seam that lives in production code. I kept it because the test platform cannot hide or minimize.
- **Spec:**
  - Cmd-Q, Cmd-W, Cmd-H and Cmd-M now work whatever holds focus, including on the remote-machine screen.
  - Cmd-A/C/X/V in text fields go through the focused editor, which is painted. That path is unchanged and still covered by the existing Command editing test.
  - Linux Ctrl keys are unchanged and tested.
- **Risk:** one app-wide interceptor does a table lookup per keystroke. It touches no persistence, wire formats, public API or concurrency.

## Discovered work (for the coordinator to file)
- **Stale focus disables every shell key on both platforms.** After the "needs you" badge (and in the other states the probe found), focus stays on an unpainted handle. Every root-div key handler is dead until something refocuses: `/` search, Escape, Ctrl/Cmd-C of selected text, history keys (Alt-arrows and Cmd-[ / Cmd-]), Tab. The fix at the cause is to reclaim focus when the focused handle is no longer painted (`FocusHandle::is_rendered`). That changes Linux behaviour, so it is not part of this ticket.

## Mac check for work_mac at 7237117996f039381d42269b4722dd87fa9db991
1. `scripts/mac/check.sh` (compile and platform tests); optionally `--full`.
2. Install and launch Docket.app from this head.
3. Click a project's "needs you" badge (the stale-focus state), then:
   - Cmd-M minimises the window; restore it from the Dock.
   - Cmd-H hides docket; bring it back.
   - Cmd-W closes the window, and the app quits because it was the last window.
4. Relaunch and press Cmd-Q: docket quits. Repeat Cmd-Q right after launch, with nothing clicked.
5. In the search field (`/`): type text, then Cmd-A selects all, Cmd-C then Cmd-V pastes a copy, and Cmd-X cuts.
6. Confirm the menu bar shows no new entries.
7. Report which shortcuts work and which do not.

No test sessions or terminals were started, so there is nothing to kill.
