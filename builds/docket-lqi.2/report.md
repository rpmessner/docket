# docket-lqi.2 — first macOS window

Commit `127e2232d73053a0e5c5a4f884fd1dcc8f22d729` on `feat/docket-lqi.2-mac-first-window`, after fast-forwarding to `origin/feat/docket-dnc.37.3-split-desk` (`0f1d835`). The coordinator pushed it. Build checks passed. **Owner trial pending**: first paint, ticket detail and exit on close are not verified. No Mac contact, windows, captures, browser preview or scratch terminals. The pre-existing untracked `tickets/docket-lqi.2.md` was left alone.

## Changes and checks

- `docket-platform` keeps inotify, openat2 and primary selection on Linux. On macOS watch creation, protected opens and notifications return named Unsupported errors. Selection does not touch the clipboard. Startup names the unavailable services. Window creation errors go to stderr before GPUI asks AppKit to terminate. Existing XDG paths and nonfatal socket setup suffice for this trial. Updated `docs/platform.md`.
- Only dependency change: moved the optional `gpui_platform` 0.3 `wayland` feature to Linux in `crates/docket-platform/Cargo.toml`; shared `test-support` stays on for capture. No version, default feature, notify-rust or lockfile changes. Locked feature trees: Linux default includes Wayland and notify-rust, Darwin default includes gpui_platform_macos without either. Neither CLI-only tree includes GPUI.
- Local Darwin check stopped at GPUI 0.3.0's missing shaders.metallib (Apple-host build script). The coordinator confirmed [hosted run 49394546001](https://github.com/rpmessner/docket/actions/runs/49394546001) green at `127e223`: both locked CLI builds in separate targets ran `show docket-lqi`; `cargo test --workspace --locked --no-run` passed. Log: arm64 Rust 1.100.1, Xcode 16.4 (16F6), macOS SDK 15.5, Apple Metal 32023.620, metallib found. No display tests run. Workflow approval: docket-q-358b72331db70018.
- Linux fallback tests first failed against the real opener and watcher, then passed against the unsupported backend. Notification refusal, Linux edit/rename and boundary tests passed. `docket check` in main returned valid with unrelated claim warnings.

## Review against 4c1596021dc9c2a1df96587c205a2f2e277c0830

Separated upstream qki/vpx changes through `0f1d835` from the eight files in this slice. `git diff --check` clean.

- Standards: fixed test fixture write, lint and formatting issues. No new state machine or OS selection outside platform. No open findings.
- Spec M1/M2: fixed the risk of losing the open error when AppKit terminates before `run` returns. Code and compile checks complete; interactive behavior remains for the owner. M3 onward, including runtime fallback, native services and shortcuts, is out of scope.
- Risk: no persistence, wire, or shared config format change. The protected-read test refuses an existing readable file. Watch creation fails before arming, so the snapshot loads once without entering a refresh loop. Linux watcher test passed. No open code findings. The hosted check depends on the tracked epic `docket-lqi` remaining readable.

## Linux gate

`nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited 0 on the committed tree. Test output included missing evidence/recommendation warnings. Final excerpt:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (514 tests, 0 expectations)
Ran 10 tests in 0.305s

OK
```

## Try it

Owner only on `work_mac`. From the root of a normal checkout of this branch with Rust stable via rustup, full Xcode and Metal installed, paste this block. It lists just the checkout in temporary XDG folders, keeps `hc` off PATH and launches again from outside the repo after the first window closes.

```sh
(
  set -eu
  repo=$(pwd -P)
  trial=$(mktemp -d /tmp/docket-trial.XXXXXXXX)
  export PATH="$(dirname "$(rustup which cargo)"):/usr/bin:/bin:/usr/sbin:/sbin"
  export CARGO_TARGET_DIR="$repo/target"
  export XDG_CONFIG_HOME="$trial/config" XDG_STATE_HOME="$trial/state"
  export XDG_DATA_HOME="$trial/data" XDG_RUNTIME_DIR="$trial"
  mkdir -p "$XDG_CONFIG_HOME/docket"
  printf "repos = ['%s']\n" "$repo" > "$XDG_CONFIG_HOME/docket/config.toml"
  rustc -V
  xcodebuild -version
  xcrun --sdk macosx --show-sdk-path
  xcrun --sdk macosx metal --version
  xcrun --sdk macosx --find metallib
  cargo build --locked -p docket-cli
  "$repo/target/debug/docket" show docket-lqi
  cargo run --locked -p docket-cli -- ui
  cd "$trial"
  "$repo/target/debug/docket" ui
  echo 'Both windows exited.'
)
```

Select the local docket repo, click **List**, search `docket-lqi` and click the exact epic. Compare its ID, title **The docket window runs on macOS**, status and body with the CLI output. Close with the native close button. Expect a second launch with the same repo, then `Both windows exited.` after closing again. Report any mismatch or hang. Don't exercise owner actions. Watch warnings are expected; reopen for edits. Protected documents/evidence/cache reads, notifications, primary selection, Herdr routing, Command bindings and app installation are not part of this trial. No walkthrough, database or recording applies to this native owner-only check.
