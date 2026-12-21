# docket-xg4.26: Integration at 5ee53984

Merged `5ee53984cd9ed73f99097125717a324c31678642` in `c39efbcfdbcd95639d87e668da63ea5897630d17`. In the only conflict, `crates/docket-window/src/graph/tests.rs`, kept the new stages argument and the existing assertion that a vanished epic resets the camera to `Framing::Opening`. Follow-up `9b7524cc0df398b06ac8d1745f043eeb454cfdb1` adds `stage: None` to the attention-test fixture. No production changes beyond the merge. Nothing was pushed.

## Evidence

Captured: 5ee53984cd9ed73f99097125717a324c31678642 9b7524cc0df398b06ac8d1745f043eeb454cfdb1

Rebuilt both revisions and recaptured all six before/after pairs under `builds/docket-xg4.26/evidence/compare/<change>/{before,after}.png`. `t558` exited 0. The six 658 px PNGs match round 4 byte for byte. At 1198 px, ImageMagick reports zero differing pixels in every Graph-pane crop (`775x672+0+58`). The right pane now shows the integration tip’s Needs you view before and after. At both widths the large epic opens at 65%, Fit reads 39% or 47%, and the small epic still opens at 100%.

## Review

- **Standards:** The conflict resolution uses the stage-aware interface and retains a behavioral camera assertion. The follow-up changes only test data. No open Critical or Important findings.
- **Spec:** Fresh rendered captures and the window tests preserve the approved Caption strip. The right-pane change is already in the baseline. No open Critical or Important findings.
- **Risk:** No custom merge resolution in persistence or wire code. The workspace gate exercised the Graph camera reset, stage metadata, navigation history, and wire tests together. No open Critical or Important findings.

## Gate

From `~/dev/utils/docket`:

```sh
timeout 6000 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.26 --gate-timeout 5400 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

```text
check_gate docket-xg4.26: ok
gates feat/docket-xg4.26-graph-large-epics: ok
```

Exit 0 in `t55g`. `gates.json` records the exact gate and passing HEAD `9b7524cc0df398b06ac8d1745f043eeb454cfdb1` on base `5ee53984cd9ed73f99097125717a324c31678642`. `git diff --check 5ee53984...HEAD` and offline `docket check` passed. The worktree is clean. The capture and gate terminals exited; no scratch windows or child agents remain.

## Try it

From a Wayland terminal run `python3 ~/dev/utils/graphbig/.pi/try-graph-fit.py`. The isolated Harbor fixture opens at 65%; check the full title and the two centered Building/Blocked pairs. Click **Fit** for all 40 IDs, then **Next epic** for the single card at 100%. Close the window to clean up. Browser preview, database, walkthrough and recording do not apply to the native window.
