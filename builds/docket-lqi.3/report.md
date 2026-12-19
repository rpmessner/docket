# docket-lqi.3 — partial: Mac test execution pending

`feat/docket-lqi.3-share-dirs`: `0526add` implements M3, `67cc4d2` removes a redundant test clone and `2114138` clarifies the runtime diagnostic and docs for the text guard. Only the first commit is published by the coordinator. Merging `origin/feat/docket-dnc.37.3-split-desk` before the final gate returned “Already up to date” at `ea9ef12`. Coordinator will merge the test workflow when approved and rerun, unless there is a conflict. Keep this ticket open.

## Changes and evidence

- Kept the existing shared config, data, state, legacy registry and home lookups. Linux control lookup is unchanged. On macOS only, an absent `XDG_RUNTIME_DIR` selects `$(/usr/bin/getconf DARWIN_USER_TEMP_DIR)/docket`. [Apple confstr(3)](https://github.com/apple-oss-distributions/Libc/blob/main/gen/confstr.3) documents this per-user temporary location and mode 0700; [getconf](https://github.com/apple-oss-distributions/system_cmds/blob/main/getconf/confstr.gperf) exposes the value without relying on shell `TMPDIR`. The [socket field](https://github.com/apple-oss-distributions/xnu/blob/main/bsd/sys/un.h) is 104 bytes including the terminator. No new dependencies. See `docs/platform.md`.
- The Darwin resolver rejects relative paths, `..`, untrusted ancestors, links (except root-owned `/var` and `/tmp` system aliases as ancestors), wrong effective UID, non-0700 root or child, and lengths that cannot accommodate the full PID filename. It creates missing root and child privately, never repairs or falls back from a bad override.
- Linux RED: tests accepted a 0777 root and later traversed `link/run` before validation. GREEN: platform unit and directory tests passed with `window`, covering permissions, ownership mismatch, links, length, overrides, defaults, tilde and registry. CLI-only restart test passed: CLI writes request, another process uses the real window approval publisher, fresh CLI processes read both through defaults and explicit equivalent data root, neither through a different data root. No live records used.
- [Hosted macOS run 49412836356](https://github.com/rpmessner/docket/actions/runs/49412836356) at `0526add`: success in 4m36s, both CLI variants built and read a ticket, workspace tests compiled with `--no-run`. **Tests did not execute.** Run `cargo test --locked -p docket-platform --features window` (including `control::darwin` and `directories`) and `cargo test --locked -p docket-cli --no-default-features --test directories` on macOS. No Mac contact, screen checks, windows, captures, browser preview or scratch terminals. Owner trial pending.

## Review against ea9ef12f677fba1a61ea8a9ca5c19265b242c379

- Standards: fixed Clippy test module placement, redundant clone and text guard matches in prose. No protected edits or new state machine. `git diff --check` clean.
- Spec: M3 only. Mac fallback and actual shell-to-window discovery still need execution. Window claims and reuse are M4/M5, not assessed here.
- Risk: no persistence schema, public signature, protocol or Linux behavior change. Checked ancestor trust before creating directories and rechecked ownership and mode after racing creation. No open code findings; the Mac system lookup and filesystem assumptions still need the hosted test.

## Final Linux gate

`nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited 0 at `2114138` (530 Rust test passes including the boundary rerun, 0 failures). `docket check` in main valid, with unrelated claim warnings. Final output excerpt:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (533 tests, 0 expectations)
Ran 10 tests in 0.305s
OK
```

## Try it

Owner only on `work_mac`: from the docket checkout containing this change, paste this block once. When the window appears, press Return in the terminal. Expect `ui state` JSON with the printed PID, despite no XDG exports and a different `TMPDIR`. Close the window normally. Don't perform any owner actions.

```sh
(
  set -eu
  repo=$(pwd -P)
  CARGO_TARGET_DIR="$repo/target" cargo build --locked -p docket-cli
  bin="$repo/target/debug/docket"
  trial=$(mktemp -d /tmp/docket-dirs.XXXXXXXX)
  mkdir -p "$trial/.config/docket"
  printf "repos = ['%s']\n" "$repo" > "$trial/.config/docket/config.toml"
  env -i HOME="$trial" PATH=/usr/bin:/bin "$bin" ui &
  pid=$!
  printf 'Window PID %s. Press Return when visible: ' "$pid"
  read -r answer
  env -i HOME="$trial" PATH=/usr/bin:/bin TMPDIR="$trial" DOCKET_WINDOW_PID="$pid" /bin/sh -c 'exec "$1" ui state' sh "$bin"
  wait "$pid"
)
```
