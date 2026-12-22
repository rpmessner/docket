# docket-e8q: standard macOS menus

Final head: `b7b07e67f201ae2915283ed0bc7c17e5d9b3b6e1`, based on main `9b282791b7023b552c8f97e1cf6f16126d608207` (#495). Branch is clean. Implementation commits: `e1dab29b`, `60f886c9`, `12754af5`; `b7b07e67` merged the announced main tip without conflicts. Nothing pushed.

## Changed

Docket installs the approved native menu bar on macOS only. Menu rows reference the existing `Shortcut` table for their Command chords. Edit, Minimize, and Close Window dispatch through the focused window's existing keyboard handlers. Hide and Quit use the existing app operations. Linux installs no menu and its keyboard mappings are unchanged.

Visual change: docket-menu
Visual change: edit-menu
Visual change: window-menu

## Verified

- `cargo test -p docket-window --lib menu_bar::tests --locked --offline`: 3 passed. The empty installer first failed `menu_installation_uses_shared_bindings` with no menus; disabling the Close callback first failed `close_menu_item_runs_the_window_shortcut` because the test window remained open. Both pass with the adapter. The third test checks that the one menu action rejects JSON input.
- `cargo test -p docket-platform --features window desktop::shortcuts::tests --locked --offline`: 3 passed. The new chord test first failed with `None` instead of `cmd-h`; all eight rows now match the approved labels and resolve correctly for Command, not Control. The unchanged Linux modifier test passed.
- The archived Python capture tests ran against the final Python helper: 3 passed (independent output paths, partial failure, and appearance changes). The Swift capture logic matches the approved prototype except for its opening comment. Linux did not run it.
- `git diff --check` passed against both the brief base and the merged main tip. `docket check` returned `valid: true` with existing ticket warnings.

### Final gate

Exact invocation after the merge, in Herdr terminal `t5kk`:

```sh
cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-e8q --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

```text
check_gate docket-e8q: ok
gates feat/docket-e8q-mac-menus: ok
```

Exit 0. `builds/docket-e8q/gates.json` records that single command at `b7b07e67f201ae2915283ed0bc7c17e5d9b3b6e1`. The original gate failed on GPUI's generated JSON action signature; the approved typed action fixed it. An intervening gate was stopped when main moved; the run above replaced it. Build terminals are finished: `t5g3`, `t5gc`, `t5gm`, `t5gs`, `t5gy`, `t5h2`, `t5h5`, `t5h7`, `t5ht`, `t5j0`, `t5j7`, `t5jb`, `t5jf`, `t5jp`, `t5kk`. No interactive child or scratch window was started.

## Protected changes

- `guard/text-baseline.toml:2`: raised `max_expectations` from `0` to `1`. The only new expectation is `crates/docket-window/src/menu_bar.rs:30–36`, on the GPUI-required `Action::build` signature. It discards the parameter and always rejects JSON. Owner authorization: `docket-q-4b8febf242d9fe1d`; exact staged-config approval: `docket-q-bdea460827b978d3` (fingerprint `8a30148e83f81eb049e9e16de49b0af53e1a9c2dbe58ddd81db343acffcc5f67`).
- `scripts/mac/capture-menu-prototype.py:1–133` and `scripts/mac/capture-menu-prototype.swift:1–196`: added the two approved capture helpers. The Swift helper logs only owner, layer and bounds for obstructing windows and refuses the image. No other protected file changed; the platform boundary test is untouched and passed.

## Review notes

- **Standards:** Fixed the generated-action lint failure with one private typed adapter and the two owner approvals above. No other suppressions or platform-boundary changes. No open Critical or Important findings.
- **Spec:** The headless GPUI test checks the exact three menus, separator, eight labels, one shortcut per row and available actions. No extras are added by Docket. Linux uses the existing path. Native rendering, OS-added rows, and AppKit activation are left to the Mac checks below.
- **Risk:** The displayed binding cannot intercept normal keyboard dispatch because its GPUI context is not installed on any view. The headless test proves that clicking Close still reaches the real window shortcut interceptor; the test failed when the callback was removed. Native focus and activation through AppKit remain unverified. No wire, persistence or config format changed. Overlapping windows still prevent captures by design.

## Try it

No web preview, browser recording, walkthrough JSON or database applies. The coordinator requests these commands on work_mac, from an isolated checkout of the exact head, after checking permissions and approving any required toolchain setup:

```sh
test "$(git rev-parse HEAD)" = b7b07e67f201ae2915283ed0bc7c17e5d9b3b6e1 && RUSTUP_HOME="$(mktemp -d /tmp/docket-e8q-rustup.XXXXXX)" scripts/mac/check.sh --full
test "$(git rev-parse HEAD)" = b7b07e67f201ae2915283ed0bc7c17e5d9b3b6e1 && python3 scripts/mac/capture-menu-prototype.py
```

The capture command seeds disposable Orchard and Waypost tickets, uses isolated home/config/state/runtime paths, and closes its scratch windows. Expect three PNGs under `.pi/design/docket-e8q/{docket-menu,edit-menu,window-menu}/standard-dark.png` in Dark appearance. There is no before picture or manifest. In an isolated scratch session, also click the eight rows and try the displayed shortcuts: check the four Edit operations with made-up text, confirm Hide and Minimize restore normally, and confirm Quit and Close Window exit. Native checks and exact-head pictures are **not verified by this build**; no Mac window was opened or captured here.
