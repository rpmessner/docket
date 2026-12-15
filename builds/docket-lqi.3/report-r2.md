# docket-lqi.3 — shared directories on macOS

Linux gate passed at `6af81320acd507fd723033faf78cbb523bf515ff` on `feat/docket-lqi.3-share-dirs`. This merge includes all 296 incoming commits through `648129aa4ec183250c38460087e1628f2d829632`, confirmed against the remote after testing. Clean worktree. No push, PR, child terminals or window launches.

## What changed

`0526add` added the Darwin resolver, path table and restart test. `67cc4d2` and `2114138` refined tests and diagnostics. `3bbc42a` and `6af8132` merged integration. The latest merge preserves the protected-read and FSEvents notes in `docs/platform.md` and updates the restart test for immutable receipts. No window changes were needed.

CLI and window keep the common absolute XDG paths, falling back to `~/.config`, `~/.local/share` and `~/.local/state`. Requests and watched approvals stay under data, not runtime. The legacy registry remains independent. Linux still requires an absolute `XDG_RUNTIME_DIR`. On macOS only, an absent variable selects `docket` beneath `/usr/bin/getconf DARWIN_USER_TEMP_DIR`, Apple's [private per-user temporary directory](https://github.com/apple-oss-distributions/Libc/blob/main/gen/confstr.3), independent of shell `TMPDIR`.

Darwin checks ancestors before creating the runtime root and child, then requires effective-user ownership and mode 0700 for both. It refuses relative paths, `..`, unsafe parents, links (except root-owned `/var` and `/tmp` system aliases as ancestors) and paths too long for a ten-digit PID, `.sock` and terminator in 104 bytes. Invalid overrides never trigger fallback.

## Review

Reviewed the slice from `ea9ef12f677fba1a61ea8a9ca5c19265b242c379` and isolated the final five-file diff against merged base `648129a`. `git diff --check` passed.

- **Standards — ready.** Fixed a disallowed untyped JSON value in the CLI test with a typed verdict. Platform-specific code stays in `docket-platform`. No new state machine, dependencies, protected-file changes or lint exceptions relative to integration.
- **Spec — ready for Mac verification.** Fixed the stale `Approval::publish` call in `crates/docket-cli/tests/directories.rs` and removed the obsolete missing-XDG error claim from the platform notes. The test uses `Store::resolve` and `publish` in a fresh process. A fixed local `gh` fixture returns the same head even when approval is missing. Checking the head alone would no longer prove persistence; the test checks the boolean and reason as well. No open M3 code findings. M4 claims and M5 launch/reuse are outside this review.
- **Risk — ready.** No change to approval policy, persistent formats, wire protocol, public signatures or Linux path logic. Fresh CLI processes saw `Requested` and `owner_approved` with default and equivalent explicit data paths, neither with a separate data path (`missing` for the same head). Scratch Git checkout only; no live records or network needed. Directory checks validate existing entries after competing creation. No open code findings; real Darwin filesystem and discovery remain unverified.

## Evidence

Linux focused `cargo test --locked -p docket-platform --features window`: 20 unit tests plus boundary and directory table passed, including ownership, modes, symlinks, length, missing/relative/absolute values, tilde and registry. `cargo test --locked -p docket-cli --no-default-features --test directories`: initially failed to compile against the removed publisher, then passed (1/1). Focused CLI Clippy passed after the typed verdict change. Main-checkout `docket check` valid, no errors, unrelated claim warnings.

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0. Rust totals including boundary rerun: 747 passed, 0 failed, 0 ignored. Final output excerpt:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (752 tests, 0 expectations)
Ran 10 tests in 0.235s
OK
```

## Not verified

No hosted run at this head. The [earlier Mac build](https://github.com/rpmessner/docket/actions/runs/49412836356) at `0526add` compiled tests only. Coordinator: use `macos.yml` with `full=true` after publication to execute both the Darwin fallback/socket test and CLI restart test. Hosted tests cannot confirm a visible window or discovery from a fresh shell. No Mac contact, screenshot or browser preview.

## Try it

Owner only: from the Mac checkout containing this change, paste this block once. Press Return when the disposable checkout appears in the window. Expect `ui state` JSON with the printed PID despite no XDG exports and a different `TMPDIR`. Close the window normally without taking any owner actions.

```sh
(
  set -eu
  repo=$(pwd -P)
  CARGO_TARGET_DIR="$repo/target" cargo build --locked -p docket-cli
  bin="$repo/target/debug/docket"
  trial=$(mktemp -d /tmp/docket-dirs.XXXXXXXX)
  git clone -q --local "$repo" "$trial/demo"
  mkdir -p "$trial/.config/docket"
  printf "repos = ['%s/demo']\n" "$trial" > "$trial/.config/docket/config.toml"
  cd "$trial"
  env -i HOME="$trial" PATH=/usr/bin:/bin "$bin" ui &
  pid=$!
  printf 'Window PID %s. Press Return when visible: ' "$pid"
  read -r answer
  env -i HOME="$trial" PATH=/usr/bin:/bin TMPDIR="$trial" DOCKET_WINDOW_PID="$pid" /bin/sh -c 'exec "$1" ui state' sh "$bin"
  wait "$pid"
)
```
