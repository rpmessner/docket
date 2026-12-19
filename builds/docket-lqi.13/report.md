# docket-lqi.13 — Graph gestures (partial verification)

`de2d2799e58e6ec3641671a3fbd75364ed0e7b58` on `feat/docket-lqi.13-graph-gestures`. Integration merge reported already up to date at `ea9ef12`. The coordinator pushed. Linux gate and hosted Mac compilation passed. **Hosted Mac test execution and the owner's trackpad check are pending.** No Mac contact, window, screenshot, browser, scratch terminal or ticket close.

## Changes and evidence

- `crates/docket-platform/src/graph_input.rs` translates GPUI 0.3.0 events. AppKit supplies signed precise deltas including momentum; no preference lookup or second inversion. Mac lines retain wheel zoom. Linux pixels and lines stay wheel steps; pinch is ignored there.
- `crates/docket-window/src/graph.rs` pans in hundredths of a logical pixel, carries fractional pinch changes and shares the pointer-relative 25–300% clamp with wheel zoom. The Graph legend reflects the controls. No gesture lifecycle needed: each event is incremental, including movement after touch end. Drag, Timeline and List handlers unchanged.
- Red: `cargo test --locked -p docket-window graph_pan_follows` got 110% instead of 100% on diagonal pixels; `cargo test --locked -p docket-window graph_pinch` stayed at 100% instead of 110%. Green: `cargo test --locked -p docket-platform -p docket-window --features docket-platform/window graph_` passed 1 platform and 19 window tests. Replays check both signed directions, momentum, selection/history, pointer projection at limits, small increments and line-wheel logging. `docket check` in main returned valid with an unrelated claim warning.
- [Hosted macOS run 49413067160](https://github.com/rpmessner/docket/actions/runs/49413067160) succeeded on this SHA: both locked builds, both ticket reads and workspace `--no-run`. **No Mac tests executed.** After workflow approval, merge the integration tip and request hosted execution of platform `graph_native_input` and window `graph_` tests. Do not infer hardware behavior from compilation or Linux replays.

## Review against ea9ef12f677fba1a61ea8a9ca5c19265b242c379

### Standards
No open findings. Target selection stays behind the window feature in platform. No new interaction modes, dependencies, guard changes or exceptions. Diff check clean.

### Spec
Updated the existing wheel burst fixture to use lines rather than Mac pan input. No open code findings for M12. Real event delivery, system direction, surrounding content and native swipe conflicts require the owner. GPUI translates a separate ended Swipe to Navigate; M11 owns arbitration. No heuristic suppression of mouse navigation.

### Risk
No persistence, wire, shared config or concurrency changes. The new platform API is Graph-only. Linux gate ran `graph_native_input`, `graph_wheel_logs_one_zoom_per_burst_and_no_tick_navigation`, `pan_is_one_press_and_one_end_with_the_final_pan` and the new history/anchor replays, all `ok`. No open regression found.

## Final Linux gate

`nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited 0. Existing missing-evidence and missing-recommendation warnings. Excerpt:

```text
test result: ok. 315 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 28.96s
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (532 tests, 0 expectations)
Ran 10 tests in 0.273s
OK
```

## Try it

Owner only, on `work_mac` from the docket checkout containing this commit, paste:

```sh
(
  set -eu
  trial=$(mktemp -d /tmp/docket-graph.XXXXXXXX)
  export XDG_CONFIG_HOME="$trial/config" XDG_STATE_HOME="$trial/state" XDG_DATA_HOME="$trial/data" XDG_RUNTIME_DIR="$trial"
  mkdir -p "$XDG_CONFIG_HOME/docket"
  printf "repos = ['%s']\n" "$(pwd -P)" > "$XDG_CONFIG_HOME/docket/config.toml"
  cargo run --locked -p docket-cli -- ui
)
```

With Natural scrolling on and then off, compare List scrolling with Finder, then open Graph → an epic tile. Over a card, slide two fingers diagonally and release: expect pan and momentum in the system direction, not zoom. Pinch both ways: the point under the pointer stays fixed and zoom stops at 25% and 300%. Drag should still pan and a notched wheel should zoom. Expect no history travel, selection change or movement in the adjacent pane. Restore the original setting and close the window.
