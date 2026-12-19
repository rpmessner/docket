# Report: docket-s8y, round 4 (hover captures)

Status: PARTIAL. Hover captures are not produced. The sandbox launch works; the headless seat has no pointer.

## Summary
- Sandbox: config written at the literal path the dotfiles coordinator gave
  (`printf "repos = ['/tmp/s8y-sway/demo']\n" > /tmp/s8y-sway/config/docket/config.toml`). Not refused.
- Headless sway (HEADLESS-1, 1400x900) on its own runtime and XDG dirs under `/tmp/s8y-sway`. Launch of the
  scratch `docket ui` via `swaymsg exec env ... docket ui` accepted; the window renders the made-up demo repo.
- Befores were built at the integration tip d84186e2 (worktree, `cargo build -p docket-cli`); afters at HEAD
  5dfd1650. Both binaries built.
- Pointer input does not reach the window:
  - `swaymsg -t get_seats` on the headless seat reports `capabilities: 0`, so no `wl_pointer`.
    With `WLR_LIBINPUT_NO_DEVICES=1` the same. Restarted without it: still 0.
  - `swaymsg 'seat - cursor set X Y'` moves the cursor, but a cursor move and a press/release on the Timeline tab
    (218,105) left the window unchanged (Board still selected). Finished-card hover at (400,380): capture
    identical to rest (ImageMagick AE 0.3 px).
  - No virtual pointer: `/dev/uinput` is `root:root` with an ACL I don't have write access to; wlrctl and ydotool
    are not installed; no virtual-pointer client available.
- Stopped: my sway is stopped (`swaymsg exit`, pid checked). My temporary worktrees (`/tmp/s8y-tip`,
  `/tmp/s8y-before`) are removed. The docket window closed with sway.

## Evidence
- Captured: none complete. `Captured: d84186e2 5dfd1650` is NOT claimed: no before/after pair exists.
- One whole-window rest capture, tip binary, 1198 dark: `evidence/before-finished-1198-dark-rest.png` (grim, HEADLESS-1).
- Not produced: befores/afters at rest and hovered, Finished card and timeline row, 1198 dark and 658 light.
  No manifest.json rows for hover captures.

## Options to finish (for you or the owner)
1. A virtual pointer for the headless seat: grant write access to /dev/uinput for a uinput mouse, or install wlrctl
   (wlr virtual pointer), so the seat has a pointer capability.
2. Or an approved alternative input path for hover.
3. Light appearance at 658 needs a theme choice too: the window defaults to the dark palette in this sandbox.

## Review
- No code changed this round. Standards and Spec as before (report.md, report-r3.md).

## Commits
- None this round. HEAD 5dfd1650 (merge of d84186e2).

## Final gate
`timeout 3600 .../closeout.py gate docket-s8y --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` (no outer flock)
Result: `check_gate docket-s8y: ok`, `gates fix/docket-s8y-hover-reflow: ok`, EXIT 0, at 5dfd1650.

## Try it
No preview: native window. No terminals or child sessions were started.
