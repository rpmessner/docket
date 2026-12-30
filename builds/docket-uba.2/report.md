# docket-uba.2 — saved-column Board

Board commit `48486b267182da4c2c1292488c4637362ba08bba`; header fix `d8c4c46a562a32bcca705c261067f110d05fe58e` on `feat/docket-uba.2-board`. Nothing was pushed. The old pages are still the default. `DOCKET_SAVED_BOARD=1` turns on the Board for the scratch fixture; the owner’s activation decision is still open. No proposed columns are substituted: the read-only main-checkout copy loaded 761 tickets and had zero saved-column files, so all 761 belong in Backlog until the switch.

The Board keeps the four active columns visible at 972 × 595. Backlog and Done fold, long columns scroll independently, and the Review desk opens over the board. Drag and keyboard moves use the same saved-column write. Move feedback does not shift the lanes, and stage text truncates before ticket numbers do. Build start and close-out are unchanged.

## Evidence

Captured: `4ba15c4b760907c96a8de41d8c47378d03fa20d6` → `d8c4c46a562a32bcca705c261067f110d05fe58e`. Both Board after pictures and the Review desk picture are from the head shown here. The other extras are unchanged from `48486b267182da4c2c1292488c4637362ba08bba`. Normal-profile binaries, private Sway, fictional Harbor tickets. No scratch windows remain.

- [972 × 595 before](evidence/before-972.png) · [after](evidence/after-972.png)
- [1642 × 685 before](evidence/before-1642.png) · [after](evidence/after-1642.png)
- [Drag](evidence/drag-972.png) · [saved](evidence/drag-saved-972.png) · [keyboard](evidence/keyboard-972.png) · [saved](evidence/keyboard-saved-972.png) · [Review desk](evidence/review-desk-972.png) · [List](evidence/list-972.png) · [Graph](evidence/graph-972.png)

Native pointer and key-down/key-up replay both saved Ready. `docket ticket-state --json` confirmed `harbor-11` and `harbor-12`; Graph showed both as Ready. All six focused Board tests passed after the header fix, including Close’s placement and behavior. I also verified Close with a native click at 972 × 595. The rerun of Clippy still reported only main’s eight findings.

## Checks

Rust 1.101.0: fmt, cargo-deny, lint floor, text guard, Python (116 tests), and `docket check` passed. Clippy stopped on the same eight findings as 4ba15c4b; the branch added none. The workspace run passed all non-window targets. Besides Board issues fixed and rerun in the focused tests, the full window run failed `owner_unfixable_picture_offers_send_back`; that test fails with the same `saved.is_some()` assertion when run alone on both the branch and 4ba15c4b. Logs are in the worktree’s `.pi/` folder. The opt-in List and Graph still use the legacy local/project badge counts, which can include Go; the Board’s needs-you count excludes it.

## Try the fixture

From the build worktree in your Wayland session:

```sh
fixture="$PWD/.pi/preview"
run=$(mktemp -d /tmp/docket-board.XXXXXX)
socket=$WAYLAND_DISPLAY
case "$socket" in /*) ;; *) socket="$XDG_RUNTIME_DIR/$socket" ;; esac
env DOCKET_SAVED_BOARD=1 XDG_RUNTIME_DIR="$run" WAYLAND_DISPLAY="$socket" \
  XDG_CONFIG_HOME="$fixture/config" XDG_DATA_HOME="$fixture/data" \
  XDG_STATE_HOME="$fixture/state" "$PWD/target/debug/docket" ui
```

Open Backlog and drag **Check mooring 13 signage** to Ready. Then focus a card, press Space, choose with the arrow keys, and press Enter. Click **1 needs you** to open the Review desk over the same lanes.
