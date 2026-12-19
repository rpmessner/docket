# docket-lqi.16 — system appearance

Commit `a4b54ccc8d6c08ddd4e3926999d4cee2ec6839bb` on `feat/docket-lqi.16-system-appearance`. Linux gate and hosted Mac compilation passed. **macOS test execution and the owner’s live check are pending.** The coordinator pushed. Integration branch `origin/feat/docket-dnc.37.3-split-desk` already up to date before the gate. No scratch terminals, native windows, captures or Mac contact. Left the two pre-existing untracked ticket files alone.

## Standards

Reviewed `ea9ef12f677fba1a61ea8a9ca5c19265b242c379...a4b54cc`. `docket-platform/src/desktop.rs` selects the source, translates all four GPUI appearances to Light or Dark and registers the repaint callback. GPUI owns current state; no duplicate state machine, polling or platform conditionals in views. Fixed Clippy’s test module placement. No open standards findings. Updated `docs/platform.md`.

## Spec

M13 appearance only. System mode returns no file path, so the model neither reads nor watches Omarchy. The window uses the effective appearance even before the model arrives. Editors, project picker, shortcuts and tooltips resolve cached palettes again on render, including after a switch. Linux retains its file and dark fallback. No changes to fonts, chrome, tone derivation or role assignments. Check for overlap with PR 154 in `theme.rs`. No open code findings. Native callback delivery, actual repaint and contrast at both widths remain unverified. Font and title bar checks belong to lqi.15.

## Risk

No persistence, wire, config or concurrency changes. Existing `theme_source()` signature retained. Safety fact tested on Linux: file mode ignores all GPUI appearances and preserves a parsed custom background; system mode never supplies a watch path. GPUI 0.3.0 updates its cached appearance before notifying observers (`window.rs:3598`); the callback refreshes the window without reloading the model. Linux tests exercise the policy and palettes, not native event delivery. No open API findings. Light foreground/background calculated contrast 10.89:1, foreground/selection 7.09:1; status colors against the selection fill alone range 4.11–4.34:1, so inspect hovered status labels on screen. These calculations are not visual evidence.

## Verification

- Red: platform tests got an Omarchy path instead of None and None instead of Some(Light); window test retained the dark/custom palette on light. Green: `cargo test --locked -p docket-platform -p docket-window --lib appearance` passed 3 platform and 1 window test. Focused theme tests and Clippy passed. `git diff --check` clean. `docket check` in main valid with unrelated claim warnings.
- [Hosted run 49414411422](https://github.com/rpmessner/docket/actions/runs/49414411422) succeeded in 3m55s at this SHA (verified via `gh run view` and `gh run watch`). Both locked builds read the ticket and workspace tests compiled with `--no-run`. Coordinator confirmed the execution job awaits approval. Re-run after approval, including `cargo test --locked -p docket-platform --features window appearance` and `cargo test --locked -p docket-window --lib appearance`.
- `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited 0. Test diagnostics included missing evidence/recommendation and offline notification messages. Excerpt:

```text
test desktop::appearance_tests::appearance_tracks_live_changes_only_for_system_themes ... ok
test desktop::appearance_tests::linux_uses_the_theme_file ... ok
test desktop::appearance_tests::system_appearance_has_no_file_to_read_or_watch ... ok
test theme::tests::live_appearance_replaces_cached_colors_but_file_themes_stay_put ... ok
test result: ok. 313 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 18.98s
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (533 tests, 0 expectations)
Ran 10 tests in 0.270s
OK
```

## Try it

Owner only on `work_mac`, from the docket checkout at this commit. No browser, preview, database or recording applies. Set **System Settings → Appearance → Light**, paste this block, then keep Docket open on **Local → List** with `docket-lqi` in search and switch **Dark → Light** in Settings. Expect a pale window at launch, deep blue-gray in Dark, then pale again without clicking Docket or losing the query. Compare the search field, selected text, hovered labels and Graph at 658 and 1198 points; report any stale colors or unreadable text.

```sh
(
  set -eu
  trial=$(mktemp -d /tmp/docket-appearance.XXXXXXXX)
  export XDG_RUNTIME_DIR="$trial" XDG_CONFIG_HOME="$trial/config"
  export XDG_STATE_HOME="$trial/state" XDG_DATA_HOME="$trial/data"
  mkdir -p "$XDG_CONFIG_HOME/docket"
  printf "repos = ['%s']\n" "$(pwd -P)" > "$XDG_CONFIG_HOME/docket/config.toml"
  cargo run --locked -p docket-cli -- ui
)
```
