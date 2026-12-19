# Report: docket-s8y (hover reflow), round 3

Branch: fix/docket-s8y-hover-reflow in ~/dev/utils/hoverreflow. Not pushed; no PR.
Final HEAD: see the `gates ... ok` line below. Merged integration tip cb517707 (merge commit 5af41426).

## Changes this round
- Selected rail tab underline: now the old 2 px rounded bottom border, as an overlay. Measured in the
  2x shots at the same column (crop origin y=78): old accent = 4 device rows (rows 86-89), new = 4 rows
  (84-87). Same thickness and corners; the whole underline sits 1 logical px higher, which is the
  accepted box rise. Selected box height stays 30 px; label position exact (test
  `rail_tab_label_keeps_place_on_select`). Crops: `evidence/crop-selected-tab-658-light-{before,after}.png`.
- Park button: dead Timeline branch removed from `backlog::park_button`. Caller grep:

      $ grep -rn park_button crates --include=*.rs
      crates/docket-window/src/backlog.rs:    pub(crate) fn park_button(
      crates/docket-window/src/go/view/awaiting.rs:  d.child(Self::park_button(id, (&repo.root, Go), t, cx))

  The only caller passes `Go`.

## Hover captures: NOT produced (blocked by a guard)
- Headless sway 1.12 started with its own runtime dir (`/tmp/s8y-sway/run`, WLR_BACKENDS=headless) and
  output HEADLESS-1. Working.
- Made-up repo at `/tmp/s8y-sway/demo` (docket init, three epics; demo-1 has two closed tasks for the
  Finished card). Validates with `docket check`.
- Launching `docket ui` inside that session was refused by a guard, command as sent:

      swaymsg "exec env XDG_RUNTIME_DIR=... XDG_CONFIG_HOME=... WAYLAND_DISPLAY=wayland-1 .../target/debug/docket ui > .../ui.log 2>&1"

  Refusal: `BLOCKED: Owner action or unclear target: ask the owner through a docket question.`
  I did not route around it. Pointer input was not attempted.
- Input tools: wlrctl and ydotool are not installed. Sway's own cursor IPC (`seat - cursor set`) is the
  fallback, but it needs a window to hover, so it was not reached.
- Cleanup: my headless sway was stopped with `swaymsg exit`. A separate `sway -c /dev/null` process
  (pid 1101898) belongs to another session and was not touched.
- Needed to finish: owner approval for launching `docket ui` in the headless session (or a supported
  launch path the guard accepts), then pointer moves over the Finished card and a timeline row, grim on
  HEADLESS-1 at rest and hovered.

## Review
- Standards: fmt and clippy clean, zero warnings.
- Risk: no persistence, wire, public API or concurrency change. Evidence test is env-gated.

## Open items
1. Hover captures (see above).
2. Hover-only opacity is not asserted by bounds tests.
3. Invisible reserved actions remain hit-testable at rest (accepted in round 1).

## Commits (this round)
- bacb695f fix(window): round the selected tab underline; drop the dead park branch
- 5af41426 merge of cb517707
- f647168f fix(window): selected tab underline matches the old thickness and corners
- 3eb971e7 test(window): remove bounds probe

## Final gate
`flock .../gate.lock timeout 3600 .../closeout.py gate docket-s8y --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`
Result: `check_gate docket-s8y: ok`, `gates fix/docket-s8y-hover-reflow: ok`, EXIT 0, at 3eb971e7.
(First attempt refused: main checkout lock busy; retried after 4 min, passed.)

## Try it
No preview: native window. No child sessions or terminals were started.
