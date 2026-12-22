# docket-e8q: Mac menu bar mockup

Branch: `design/docket-e8q-menu-bar` · HEAD: `e572bd7ac19bf07a53d2e3322a1a9e4679e96439`. No newer integration tip merged in this round.

`capture-menu-prototype.swift` now prints one stderr line per window that blocks a capture, with only `owner`, `layer`, and `bounds=(x, y, width, height)`. It still refuses the same overlaps and saves nothing for a refused shot. The single native shot, masked status area, and independent PNG saves are unchanged. The earlier Mac run reported the expected docket AX rows and refused an overlap. A window layer alone does not establish that its pixels are invisible, so I did not add an exemption.

## Mac evidence

work_mac ran `python3 scripts/mac/capture-menu-prototype.py` successfully at this HEAD in Dark appearance. The owner picked **Standard menus** (`docket-q-8aa392fa660f9733`). I opened all three pinned PNGs and confirmed that each shows its native menu title, open dropdown, and shortcuts. macOS adds the other items, including AutoFill, Dictation, and Emoji & Symbols in Edit and the tiling controls and current-window row in Window. The black area to the right of the menu titles is the capture mask, not part of the menu bar.

### docket-menu

AX rows: Hide docket, Quit docket.

Image: https://github.com/rpmessner/docket/blob/111617238ad9841df1f563ecfee28a3232f44d44/docket-e8q/docket-menu/standard-dark.png?raw=true

### edit-menu

AX rows: Cut, Copy, Paste, Select All.

Image: https://github.com/rpmessner/docket/blob/111617238ad9841df1f563ecfee28a3232f44d44/docket-e8q/edit-menu/standard-dark.png?raw=true

### window-menu

AX rows: Minimize, Close Window.

Image: https://github.com/rpmessner/docket/blob/111617238ad9841df1f563ecfee28a3232f44d44/docket-e8q/window-menu/standard-dark.png?raw=true

## Review notes

- **Standards:** No findings in the diagnostic diff; it still uses the same fail-closed check before saving.
- **Spec:** The added lines contain only the three requested metadata fields. No menu layout, screenshot geometry, or saving behavior changed.
- **Risk:** An overlap may still prevent a capture, by design. Neither window titles nor pixels are logged. The successful Mac rerun did not exercise the refusal log. Activating menu commands and verifying their effects is for the real build.

## Gates

`python3 -m unittest discover -s scripts/mac -p test_capture_menu_prototype.py` passed 3 tests immediately before commit. `git diff --check e161db2c...HEAD` passed at the final head. `docket check` in the main checkout returned `valid: true` with warnings.

The final gate runner refused before running any check. No passing receipt exists for this head. Exact invocation:

```sh
cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-e8q \
  --gate 'cargo fmt --all --check' \
  --gate 'env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 RUSTC_WRAPPER=/usr/sbin/sccache nice -n 19 cargo test -p docket-window --lib menu_installation_uses_shared_bindings --locked --offline' \
  --gate 'env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 RUSTC_WRAPPER=/usr/sbin/sccache nice -n 19 cargo test -p docket-platform --features window desktop::shortcuts::tests --locked --offline' \
  --gate 'python3 -m unittest discover -s scripts/mac -p test_capture_menu_prototype.py' \
  --gate 'git diff --check 5577bb763e96cd1b3390ed2819405d412f19b763...HEAD'
```

```text
refused at check_gate docket-e8q: expected default branch main
completed: none
remaining: check_gate, gates
```
