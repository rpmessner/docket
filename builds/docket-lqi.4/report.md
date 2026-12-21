# docket-lqi.4 — address one Mac window

Linux gate and [full hosted Mac rerun](https://github.com/rpmessner/docket/actions/runs/49626880091) passed. Both Mac builds, platform, core, CLI-only and offscreen window suites succeeded. The log confirms the claim race, closed-peer drain, events summary and all five `window_address` tests passed. No open review findings. Branch `feat/docket-lqi.4-address-window`, clean at `1909cd2b5c00ee786e9510aac5478063fd034d6a`.

`3460b3e` uses the existing runtime directory lock before discovery and bind on Mac, without enabling Linux desktop installation or focus. State and send reject a mismatched PID. Reads and writes share deadlines across partial transfers (10 s read, 5 s write). Writes enforce the wire reader's 16 KiB header bound and a 256 MiB payload ceiling. Events read at most two 4 MiB journal segments plus one overflow byte before printing. `d4e9fa5` handles Darwin shutdown during a read. `1909cd2` merges integration `7f8413e` as requested.

## Evidence and review

- **Standards:** Reviewed from `e8a700d4fa678c1c11b7b86f750b441e4fdb7342`, then isolated the seven changed files against `7f8413e`. Fixed Clippy findings including lossy test decoding. Production OS calls remain in platform. Existing launch decisions, async accept, worker dispatch and endpoint identity checks are reused. No dependency, protected-file, lint exception or boundary changes. `git diff --check` passed.
- **Spec:** The pre-fix CLI accepted wrong-PID state and oversized events. The pre-fix writer accepted an oversized header. All three regression tests now pass on Linux. Tests also cover two racing claims before bind, kill/reclaim, stale PID replacement, 0600 mode, cleanup, failed decode followed by another connection, malformed JSON, missing terminator, missing/stale/linked/ambiguous/selected peers, a silent peer and an unread reply. M5 native focus and M8 journal rotation are separate slices.
- **Risk:** A directory lock leaves no stale claim file. Process exit releases it. Discovery does not unlink another PID's socket. No changes to persistent data, CLI syntax or JSON encoding. Rust `Connection` is now a wrapper rather than an alias; raw stream fixtures convert with `From<UnixStream>`. Existing workspace callers compile. The first [hosted run](https://github.com/rpmessner/docket/actions/runs/49621668053) passed platform tests but failed `summary_prints_actions_once_and_reads_older_log_records` before reaching `window_address`. XNU `sosetoptlock` rejects timeout changes on a shut-down socket with EINVAL. The fix drains queued bytes and EOF in nonblocking mode on that Darwin error. A regression test closes the writer before constructing the reader.

Linux `nice -n 19 env CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 scripts/gate.sh` exited 0 at the merged head. 814 Rust passes including the boundary rerun, none failed or ignored. Main-checkout `docket check` valid, unrelated claim warnings only. Final gate excerpt:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (822 tests, 0 expectations)
Ran 10 tests in 0.255s
OK
```

No child terminals, Mac desktop access, window launch, capture, push or PR by this build. Hosted tests cannot establish what appears on screen. Owner check outstanding: two isolated windows, graph navigation and event isolation.

## Try it

Owner only: from the Mac checkout containing this change, paste this block once. Press Return when both windows have loaded. The first Graph command should change A alone, the second B alone. Each state and send result should identify its printed PID, and each events output should contain only its own PID. Close both windows normally.

```sh
(
  set -eu
  repo=$(pwd -P)
  CARGO_TARGET_DIR="$repo/target" cargo build --locked -p docket-cli
  bin="$repo/target/debug/docket"
  trial=$(mktemp -d /tmp/docket-control.XXXXXXXX)
  git clone -q --local "$repo" "$trial/demo"
  cd "$trial"
  for name in A B; do
    mkdir -p "$name/.config/docket"
    mkdir -m 700 "$name/run"
    printf "repos = ['%s/demo']\n" "$trial" > "$name/.config/docket/config.toml"
  done
  env -i HOME="$trial/A" PATH=/usr/bin:/bin XDG_RUNTIME_DIR="$trial/A/run" "$bin" ui &
  a=$!
  env -i HOME="$trial/B" PATH=/usr/bin:/bin XDG_RUNTIME_DIR="$trial/B/run" "$bin" ui &
  b=$!
  printf 'A PID %s, B PID %s. Press Return when both have loaded: ' "$a" "$b"
  read -r answer
  control() { name=$1; shift; env -i HOME="$trial/$name" PATH=/usr/bin:/bin XDG_RUNTIME_DIR="$trial/$name/run" "$bin" ui "$@"; }
  control A state
  control B state
  control A send graph
  control A events
  control B state
  control B send graph
  control B events
  wait "$a" "$b"
)
```
