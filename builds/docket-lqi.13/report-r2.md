# docket-lqi.13 — Graph gestures

`feat/docket-lqi.13-graph-gestures` at `474f7ee85aa1564c18cb53040e3ec8295d7065e8` contains integration `648129aa4ec183250c38460087e1628f2d829632` (verified by `git merge-base --is-ancestor`). Clean working tree and diff check. Linux gate passed. Hosted Mac execution and the owner's hardware check remain.

## Branch contents

- `de2d279` implements M12. `docket-platform/src/graph_input.rs` splits signed precise Mac scroll (pan, including momentum), line scroll (wheel zoom) and incremental magnification (pinch). It uses the OS direction without inverting again. Linux keeps both kinds of scroll as wheel steps and ignores pinch.
- `docket-window/src/graph.rs` applies pan in hundredths of a logical pixel, accumulates fractional pinch changes and anchors zoom at the pointer within 25–300%. The Mac legend describes both controls. Drag remains available. No new gesture lifecycle: each delta stands alone.
- After earlier merge `5361a9f`, `6f4ab131282efe2cbf85e10e7ad397ab0024f447` merged split-desk. The only conflict was the test session's scroll helper. Both the Decisions tests' arbitrary pixel deltas and the Graph's line events now use the same dispatch path.
- `474f7ee` fixes the remaining wheel fixtures and exercises trackpad mode in the tab-return regression test. No product behavior changed this round.

## Review and evidence

Reviewed the original slice against `ea9ef12f677fba1a61ea8a9ca5c19265b242c379` and the resulting eight-file branch diff against `648129a`, excluding inherited integration work.

**Standards:** No open findings. Target selection and native translation remain in the window-gated platform module. No new dependencies, guard changes or lint exceptions. Platform boundary passed.

**Spec:** Fixed an important test mismatch. Five Graph wheel calls in tab, history and map tests sent pixels but asserted a zoom change. Replaying `graph_camera_returns_after_changing_ticket_tabs` with trackpad controls on Linux failed at `Some(100) != Some(100)`. `Session::wheel` now sends lines; pixel-dependent tests explicitly request pixels. The same test passed. `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 cargo test --locked -p docket-platform -p docket-window --features docket-platform/window graph_` passed 1 platform and 21 window tests. Replays cover signed diagonal motion, movement after touch end, selection and history stability, pointer anchoring, both limits, small increments and wheel bursts. No open M12 code finding.

**Risk:** The new platform API is Graph-only. No persistence, wire, shared configuration or concurrency changes. The full gate passed `graph_native_input`, `pan_is_one_press_and_one_end_with_the_final_pan`, `scroll_burst_sums_deltas_and_keeps_last_position` and the camera restoration tests. No open Linux regression found. Replays do not establish whether the OS delivers a separate Navigate event (M11).

## Final Linux gate

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0. Log: `/tmp/docket-lqi13-r2-gate.log`. Existing missing-evidence and missing-recommendation warnings. Main checkout `docket check` returned valid, with unrelated claim warnings for docket-4bo.13 and docket-icl.

```text
test result: ok. 420 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 79.43s
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (751 tests, 0 expectations)
Ran 10 tests in 0.259s
OK
```

## Not verified

Coordinator: run the hosted Mac workflow on this head. [Earlier run](https://github.com/rpmessner/docket/actions/runs/49413067160) compiled `de2d279` without executing Mac tests; it does not verify this merge. Only the owner can check native direction, momentum, pinch feel, adjacent panes and interaction with system history swipes. No Mac contact, window, capture, scratch terminals, browser preview, push, PR or ticket close.

## Try it

Owner only: from the docket checkout containing `474f7ee` on `work_mac`, run this single isolated session:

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

With Natural scrolling on and then off, compare List with Finder, then open Graph and select an epic if needed. Over a card, slide two fingers diagonally and release: expect pan and momentum in the system direction without zoom. Pinch both ways: the point under the pointer stays fixed and zoom stops at 25% and 300%. Drag should pan and a notched wheel should zoom. Expect no history travel, selection change or adjacent pane motion. Restore the original setting and close the window.
