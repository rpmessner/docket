# docket-lqi.6 — idle reload on macOS

Head `f6074db57aced5333abd41c37e8162104fd3b8d2` on `feat/docket-lqi.6-idle-reload`. M6 platform checks passed. The owner still needs to check the visible refresh. No Mac contact, window, screenshot, scratch terminal, browser, database or walkthrough. Coordinator owns publication and closure. Left untracked ticket files alone.

## Changes

- `a6fd183`: three-state `docket_fsm` table (Watching, Dirty, Failed), simulated callbacks and platform tests. `fff1b9e`: approved dependency and exact license exception. `bfdfa5c`: native subscription, startup message and `docs/platform.md`. Merged integration `36f6902` as `f0f6f33`, then approved test-job branch `e7bdee1` as `f6074db` per coordinator.
- `crates/docket-platform/src/mac_watch.rs` implements the existing Watch API. FSEvents streams cover parent trees to detect replacement. Registering another directory never stops an existing stream. Only registered directories and direct children trigger normal refreshes; a dropped batch bypasses path filtering. A single pending wake survives reads. Failures go to existing window notices. The window, Linux inotify and persistence are unchanged.
- `crates/docket-platform/Cargo.toml`: added `"dep:docket-fsm"` and `"dep:notify"` to `window`. Under macOS dependencies added `docket-fsm = { version = "0.1.0", path = "../docket-fsm", optional = true }` and `notify = { version = "8.2", default-features = false, features = ["macos_fsevent"], optional = true }`. Under dev-dependencies added `docket-fsm = { version = "0.1.0", path = "../docket-fsm" }` for Linux fake tests. `Cargo.lock` adds `"docket-fsm"` and `"notify"` under docket-platform and resolves the native dependency tree. `deny.toml` adds only `exceptions = [{ crate = "notify@8.2.2", allow = ["CC0-1.0"] }]`. Cargo deny treats `@` as exact and rejected the redundant `=`. Approvals: docket-q-0183310160f70c97, docket-q-3398838086836cf3, docket-q-05afd468e14775c2.

## Evidence

Verified `gh run view 49444995420 --log` and job results for [macos-15 run 49444995420](https://github.com/rpmessner/docket/actions/runs/49444995420). Build succeeded, **Platform 12 passed, 0 failed**. The optional tests job failed elsewhere: CLI without window 11 passed/7 failed in the failing suite, Window 87 passed/239 failed, including GPUI reporting “Mac platform not created on main thread”. Overall workflow conclusion success is not a green full test suite. Coordinator follow-up outside M6.

`cargo test --locked -p docket-platform --features window` timed an in-place edit before awaiting the wake, the window's 40 ms batching interval, rearming and rereading the fixture. Tickets 50.85 ms, config 52.90 ms, request data 54.76 ms, Git-common-dir go records 51.88 ms. All under one second. Atomic replacement, deletion, directory rename, missing-root recreation and subsequent creation passed for all four. Overflow used a synthetic notify `Flag::Rescan` with an unmatched path, not a forced kernel drop.

An isolated test process with the four sources armed waited 60.003 s without a wake. `/bin/ps` cumulative CPU delta 10 ms (about 0.017% of one core); RSS 7376 → 7680 KiB. These measure the watcher, not a running GUI, full repository load or paint.

## Review against ea9ef12f677fba1a61ea8a9ca5c19265b242c379

- Standards: isolated the nine slice files from the two merges. Fixed Linux unused dependency by target-scoping the optional FSM and keeping a dev-dependency. Boundary and guards untouched. No open standards findings.
- Spec: Linux red tests first exposed a lost queued wake and missing ancestor registration. Hosted tests cover the platform paths above. No open implementation finding; visible one-second refresh and whole-window cost remain unverified.
- Risk: notify 8.2.2 restarts a stream on path addition; separate covering streams avoid gaps. Burst test proved one wake for 100 callbacks; failure test preserved the first error across later events. No public signature, wire, record or config format changes. No open concurrency finding. Other hosted suite failures are not claimed resolved.

`docket check` in main valid, unrelated ticket warnings. `nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited 0 at `f6074db` (fixture warnings for missing evidence/recommendation). Final excerpt:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (564 tests, 0 expectations)
Ran 10 tests in 0.280s

OK
```

Optional Linux rehearsal of the owner fixture was blocked, as was sending the literal command in an hc status message. Neither was retried. Original refusal:

```text
BLOCKED: Owner action or unclear target: ask the owner through a docket question.
Command: (set -eu; bin=$PWD/target/debug/docket; trial=$(mktemp -d /tmp/m6.XXXXXXXX); export PATH=/usr/bin:/bin:/usr/sbin:/sbin XDG_CONFIG_HOME="$trial/config" XDG_STATE_HOME="$trial/state" XDG_DATA_HOME="$trial/data" XDG_RUNTIME_DIR="$trial"; git init -q "$trial/demo"; cd "$trial/demo"; mkdir -p "$XDG_CONFIG_HOME/docket"; printf "repos = ['%s']\n" "$(pwd -P)" > "$XDG_CONFIG_HOME/docket/config.toml"; "$bin" init --prefix demo; "$bin" new 'Before edit' --status open; id=$(basename tickets/demo-*.md .md); "$bin" update "$id" --title 'After edit'; "$bin" check)
```

## Try it

Owner only on `work_mac`: from the docket checkout at this head paste this block. Keep the terminal beside the window. When **Before edit** is visible in Local → demo → List, press Return in the terminal. Without touching the window, expect **After edit** within one second, no file-watching warning and no relaunch. Close the window normally.

```sh
(
  set -eu
  cargo build --locked -p docket-cli --target-dir target
  bin="$PWD/target/debug/docket"
  trial=$(mktemp -d /tmp/m6.XXXXXXXX)
  export PATH=/usr/bin:/bin:/usr/sbin:/sbin
  export XDG_CONFIG_HOME="$trial/config" XDG_STATE_HOME="$trial/state"
  export XDG_DATA_HOME="$trial/data" XDG_RUNTIME_DIR="$trial"
  git init -q "$trial/demo"
  cd "$trial/demo"
  mkdir -p "$XDG_CONFIG_HOME/docket"
  printf "repos = ['%s']\n" "$(pwd -P)" > "$XDG_CONFIG_HOME/docket/config.toml"
  "$bin" init --prefix demo
  "$bin" new 'Before edit' --status open
  id=$(basename tickets/demo-*.md .md)
  "$bin" ui &
  app=$!
  printf 'When Before edit is visible, press Return here.\n'
  read -r answer
  "$bin" update "$id" --title 'After edit'
  wait "$app"
)
```
