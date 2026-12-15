# docket-lqi.15 — native Mac chrome and typography

Ready for coordinator publication and hosted Mac tests. Linux gate passed. The native screen check remains with the owner.

`feat/docket-lqi.15-native-chrome` now ends at `957a89e410c2d4bb85357e0516538744ff6ad78e`. This merges integration `648129aa4ec183250c38460087e1628f2d829632` into `c661f1f` without rebasing. The original change is `d0408339a3f8250a07014721defdbf1b243bcf71`. Integration has zero commits missing from HEAD. Clean worktree, no push, no scratch terminals or interactive windows.

## What ships

- `crates/docket-platform/src/chrome.rs` sets an opaque native title bar titled **docket** at open, retaining GPUI's native dragging, traffic light placement, resize and minimize defaults. `docket-window/src/lib.rs` uses those options. Existing render logic still switches between **docket** and **docket · alias**.
- The window-only platform table selects GPUI's `.SystemUIFont` for Mac UI and prose and prefers Menlo, Monaco, then Courier for code. The Mac UI skips bundled Geist registration. The shared picker in `theme/widgets.rs` supplies code throughout the window, including prose and pull numbers. Selectable pull titles retain GPUI's default family on Mac.
- The only merge conflict was in `prose.rs`. The resolution keeps integration's shared typography, including Geist and the new Linux preference for JetBrains Mono before JetBrainsMono Nerd Font. No palette changes.

## Evidence

With `nice -n 19`, `CARGO_BUILD_JOBS=3` and `RUST_TEST_THREADS=3`:

- `cargo test --locked -p docket-platform --features window chrome::`: the expanded Linux regression test first got Nerd Font and Noto Sans instead of JetBrains Mono and Geist. After reconciliation all four tests passed, including Mac policy with Geist installed, missing Menlo, and native options at 658, 1198 and full screen.
- `cargo test --locked -p docket-window machine_switch`: 1 passed. `cargo clippy --locked -p docket-platform --features window --all-targets` passed.
- `docket check` in main: valid, no errors, unrelated claim warnings. The commit hook also reported unrelated ticket warnings. `git diff --check` against integration passed.

## Review

Original slice against `ea9ef12f677fba1a61ea8a9ca5c19265b242c379`, then the seven-file net change against `648129a`.

- **Standards:** no open findings. OS selection stays behind the platform window feature. No new state machine, dependencies, lint exceptions or protected-file changes relative to integration.
- **Spec (M13):** fixed two integration conflicts in intent: unconditional Geist registration in `theme/widgets.rs` and a hardcoded Geist subject in `pulls/view.rs`. Both now respect Mac system typography. No open code findings. Appearance belongs to docket-lqi.16.
- **Risk:** fixed the Linux preference regression demonstrated by the failing test. The shared picker caches static family names, not GPUI resources; font registration remains per app. All 417 window tests and the boundary test passed. New helpers are window-only; no persistence, wire, shared configuration or worker changes. No open findings.

## Linux gate

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0. Fixture warnings: missing evidence and recommendation. Log: `target/lqi15-gate-r2.log` in the build worktree. Final excerpt:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (752 tests, 0 expectations)
Ran 10 tests in 0.283s

OK
```

## Not verified

No Mac contact or captures. [Run 49414240775](https://github.com/rpmessner/docket/actions/runs/49414240775) compiled the old head's tests only. Coordinator: run the hosted workflow for `957a89e`, including `cargo test --locked -p docket-platform --features window` and `host_uses_system_fonts_without_nerd_fonts`. Neither synthetic font lists nor hosted tests establish actual glyph resolution, crispness, title and control clearance, or full-screen transitions. No browser preview applies.

## Try it

Owner only: from the Mac docket checkout at `957a89e`, paste this once. It isolates the trial, lists only this checkout and keeps `hc` off PATH so `preview` is deliberately unavailable.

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

Expect **docket · preview** and a readable unavailable message. Choose **Local** and expect **docket**. At **658 and 1198 points wide**, check List, Graph and `docket-v4f` (select the inline `docket coordinator --json`). Look for crisp system text, fixed-width code, readable selection, no clipping and traffic lights clear of the first row. Paste `🙂` into search to check glyphs, then clear it. Minimize and restore, enter and leave full screen with green, and check the title and controls return without an overlap or extra gap. Close with red and report any mismatch.
