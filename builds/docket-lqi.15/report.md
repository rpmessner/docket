# docket-lqi.15 — native chrome and typography

`d0408339a3f8250a07014721defdbf1b243bcf71` on `feat/docket-lqi.15-native-chrome`. Linux gate and hosted Mac compilation passed. **Pending: Mac test execution and the owner's screen check.** No Mac contact, windows, captures, scratch terminals or browser work. The two pre-existing untracked ticket files were left alone. `git merge origin/feat/docket-dnc.37.3-split-desk` reported already up to date at `ea9ef12` before the gate.

`crates/docket-platform/src/chrome.rs` supplies window options and a platform font table behind `window`. `docket-window/src/lib.rs` opens with the title already set. GPUI already defaulted to an opaque native bar. We make that explicit, leaving control placement, dragging and full-screen transitions to AppKit. `view.rs` still updates the title for Local and remote aliases. `prose.rs` caches the platform choice: Mac prose uses the same `.SystemUIFont` as GPUI chrome; code prefers Menlo, then Monaco or Courier. Linux order and fallbacks are unchanged.

## Checks

- `cargo test --locked -p docket-platform --features window chrome::`: red with no initial title; red with the previous font list (`Liberation Sans` instead of `.SystemUIFont`). Green: 4 passed on Linux, including mixed installed fonts, missing Menlo, Linux choices and native options for 658, 1198 and fullscreen bounds. `cargo test --locked -p docket-window machine_switch`: 1 passed. Focused platform Clippy passed. `docket check` in main returned valid with unrelated claim warnings.
- Coordinator pushed the commit. [Hosted run 49414240775](https://github.com/rpmessner/docket/actions/runs/49414240775) succeeded, confirmed via `gh run watch --exit-status`: both locked Mac builds read the epic, workspace tests compiled with `--no-run`. No Mac tests executed. After workflow approval run `cargo test --locked -p docket-platform --features window` on macOS, including `host_uses_system_fonts_without_nerd_fonts`. Synthetic font lists and options do not establish actual font resolution, glyph quality, title placement or full-screen behavior.

## Review against ea9ef12f677fba1a61ea8a9ca5c19265b242c379

- Standards: no open findings. Platform decisions are confined to the window feature; no state machine, new dependency, suppression or protected-file change. `git diff --check` clean.
- Spec: no code findings. M13 typography and native controls only. GPUI 0.3.0 `gpui_platform_macos/src/window.rs:1052–1069,1266` uses full-size content and hides the title for a missing or transparent bar. Neither applies here. Screen evidence outstanding; appearance belongs to docket-lqi.16.
- Risk: no persistence, wire, shared config or concurrency changes. Both added functions are window-only. Linux `host_keeps_linux_preferences_and_fallbacks ... ok`, `native_bar_keeps_the_title_and_controls_outside_content ... ok`, and all 312 window tests passed. No open code findings.

## Linux gate

`nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited 0. Fixture output included missing evidence and recommendation warnings. Final excerpt:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (533 tests, 0 expectations)
Ran 10 tests in 0.361s

OK
```

## Try it

Owner only on `work_mac`: from the docket checkout at this commit, paste this block. It lists just this checkout, keeps `hc` off PATH and starts on a deliberately unavailable alias.

```sh
(
  set -eu
  repo=$(pwd -P)
  trial=$(mktemp -d /tmp/docket-chrome.XXXXXXXX)
  export PATH="$(dirname "$(rustup which cargo)"):/usr/bin:/bin:/usr/sbin:/sbin"
  export XDG_CONFIG_HOME="$trial/config" XDG_DATA_HOME="$trial/data"
  export XDG_STATE_HOME="$trial/state" XDG_RUNTIME_DIR="$trial"
  mkdir -p "$XDG_CONFIG_HOME/docket"
  printf "repos = ['%s']\n" "$repo" > "$XDG_CONFIG_HOME/docket/config.toml"
  cargo run --locked -p docket-cli -- ui --machine preview
)
```

Expect **docket · preview** with a readable unavailable message. Click **Local** and expect **docket**. At **658 and 1198 points wide**, inspect List, Graph and Backlog → `docket-v4f` (inline `docket coordinator --json`). Check crisp system text, fixed-width code, selection, no clipped rows or missing glyphs, and traffic lights clear of the first row. Minimize and restore, then enter and leave full screen with the green button. Check that the native title and buttons return without an overlap or extra gap. Close with red. Report any mismatch; no owner actions or captures needed.
