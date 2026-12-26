# docket-e8q: Window menu after unhiding

Final head: `22a33d9dfe59f10d644f1dc1b60de91bcacea443`. Merged cached main `6ee38e4a65850acb191ccfe78d667acd3f6b8841` (#504) in `e06a5596`; resolved the module-declaration conflict by keeping both `menu_bar` and `mermaid`. Worktree clean; nothing pushed.

## What changed

After Hide and unhide, AppKit can have an ordered docket window but no main window. GPUI's active-window lookup uses `NSApplication.mainWindow`, so the menu handler could return without acting. GPUI exposes a Dock reopen callback, not a general unhide callback. In `crates/docket-window/src/menu_bar.rs:79–126`, Minimize and Close Window now use the active window first, then the frontmost window reported by GPUI, then the only app window if there is no stacking information. If there are multiple unordered windows it does not guess. Both commands still run through the shared shortcut handler. Edit remains focus-dependent. No focus is forced and Linux still installs no menu.

Visual change: docket-menu
Visual change: edit-menu
Visual change: window-menu

The approved menu contents and shortcuts did not change in this round:

| Menu | Menu row | Shortcut |
| --- | --- | --- |
| docket | Hide docket | Command-H (⌘H) |
| docket | Quit docket | Command-Q (⌘Q) |
| Edit | Cut | Command-X (⌘X) |
| Edit | Copy | Command-C (⌘C) |
| Edit | Paste | Command-V (⌘V) |
| Edit | Select All | Command-A (⌘A) |
| Window | Minimize | Command-M (⌘M) |
| Window | Close Window | Command-W (⌘W) |

## Evidence

- After merging main, the original `menu_bar::tests` and `desktop::shortcuts::tests` passed (3 each). Selecting the installed Close Window menu item in GPUI's headless harness with one window but no active window then failed with `Close Window left the window open`. With the fix, Close removes the window and Minimize reaches the window operation exactly once. Final focused checks: `cargo test -p docket-window --lib menu_bar::tests --locked --offline` (5 passed); `cargo test -p docket-platform --features window desktop::shortcuts::tests --locked --offline` (3 passed, including unchanged Linux Control mappings).
- `git diff --check` passed against the brief base and updated main. `docket check` returned `valid: true` with existing ticket warnings.
- Final gate, from the main checkout in terminal `t61w`:

```sh
cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-e8q --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

```text
check_gate docket-e8q: ok
gates feat/docket-e8q-mac-menus: ok
```

Exit 0. `builds/docket-e8q/gates.json` records `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` passing at `22a33d9dfe59f10d644f1dc1b60de91bcacea443`. Other round-3 terminals `t61n`, `t61s`, and `t61v` exited. No interactive children or scratch windows started.

## Protected changes

None in this round. The branch still carries the approved round-2 baseline edit at `guard/text-baseline.toml:2` (`0` → `1`; `docket-q-4b8febf242d9fe1d` and `docket-q-bdea460827b978d3`), its single expectation at `crates/docket-window/src/menu_bar.rs:30–36`, and the two capture helpers `scripts/mac/capture-menu-prototype.py:1–133` and `scripts/mac/capture-menu-prototype.swift:1–196`, including the overlap refusal and owner/layer/bounds-only logging. The platform boundary test is unchanged.

## Review notes

- **Standards:** Uses public GPUI APIs and keeps the platform split, existing event path, and lint exception unchanged. No additional state, dependencies, or exceptions. No open Critical or Important findings.
- **Spec:** Only Minimize and Close Window gain a target when there is no active window. The approved menu inventory and shared chords still pass. Linux keeps its existing modifier map and has no menu installation.
- **Risk:** The fallback avoids arbitrary selection among multiple unordered windows. Both operations were exercised through installed menu actions with no active window; the headless test does not model AppKit's ordered-window stack or prove native menu dispatch. No public API, wire format, or persistence changes in the follow-up.

## Try it

No browser preview, walkthrough, recording, or database applies. From an isolated Mac checkout after approving any required toolchain setup, run:

```sh
test "$(git rev-parse HEAD)" = 22a33d9dfe59f10d644f1dc1b60de91bcacea443 && RUSTUP_HOME="$(mktemp -d /tmp/docket-e8q-rustup.XXXXXX)" scripts/mac/check.sh --full
test "$(git rev-parse HEAD)" = 22a33d9dfe59f10d644f1dc1b60de91bcacea443 && python3 scripts/mac/capture-menu-prototype.py
```

The capture command seeds disposable tickets, isolates its runtime and writes the three menu PNGs to `.pi/design/docket-e8q/`. There is no before picture or manifest. In the isolated interactive fixture, use **Hide docket**, unhide docket without clicking its window, then choose **Window → Minimize**. The window should minimize immediately. Restore it and repeat Hide/unhide for **Window → Close Window**; the only window should close and docket should exit. Repeat these cases with the listed shortcuts and check the four Edit commands in a scratch field. Exact-head native activation, edit behavior, shortcuts, and screenshots are not verified by this build. The previous Mac full run on `b7b07e67` reported the pull-observation flake and the separate macOS questions test (`docket-vra`); neither was changed here.
