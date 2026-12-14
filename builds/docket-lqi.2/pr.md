## Summary

The first macOS slice: docket builds on a Mac and the window is ready for its first trial there. Nothing was compiled for macOS before this, so the slice also adds the hosted Mac build check the owner approved (docket-q-358b72331db70018).

```diff
 crates/docket-platform/
+  src/unavailable.rs     macOS answers for services not built yet: file watching, protected reads, notifications
+                         each returns a named "unsupported" error; primary selection does nothing
   Cargo.toml             the Wayland feature of the window toolkit applies on Linux only (the one dependency change)
 crates/docket-window/src/lib.rs
+  start-up names the unavailable services; a window that cannot open prints why before the app exits
+.github/workflows/macos.yml
+  one read-only job on a hosted Mac: builds the window and the CLI-only variant, reads a ticket with each,
+  compiles the workspace tests without opening a window; runs on pull requests and feat/docket-lqi.* pushes
```

Linux is unchanged: same default features, same gate.

What does not work on the Mac yet, by design (later slices): live reload when files change (reopen to see edits), evidence and document previews, notifications, Herdr routing, Command-key shortcuts, an installed app.

## Try it

On work_mac only, and only you: builds never open a window there. In a checkout of this branch, with Rust (rustup), full Xcode and its Metal toolchain installed, paste this block. It uses temporary settings folders, so your real docket config is not touched.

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

A window opens. Choose the docket project, click **List**, search `docket-lqi` and open that epic: its ID, title ("The docket window runs on macOS"), status and body should match what the terminal printed just before. Close the window with the red button; a second window opens (launched from outside the checkout); close it too and the terminal prints `Both windows exited.` Warnings about file watching are expected.

## Evidence

- Hosted Mac run on the pushed commit: green. Apple silicon, Xcode 16.4, both builds read a ticket, workspace tests compile. A new run starts on this pull request.
- On Linux, tests drive the "unsupported" backend through the platform boundary: a protected read of a readable file is refused, watching fails before arming (the window loads once and does not loop), notifications are refused.
- Gate: `scripts/gate.sh` exits 0 on this branch, which contains the integration tip (re-run by the coordinator).

**Not verified:**
- No window has ever been opened on a Mac: first paint, the ticket detail and exit on close are exactly what the trial above checks. No capture exists, by the owner's rule.
- Compiling for macOS from this Linux machine is not possible (the toolkit's shaders need Apple's tools), so the hosted job is the only compile check.
- The hosted job reads the ticket `docket-lqi`; it would need a different ticket if that file were ever removed.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

Adds the repo's first GitHub Actions workflow: every pull request now starts a hosted Mac build (read-only token, no secrets, actions pinned by commit). It is not a required check.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
