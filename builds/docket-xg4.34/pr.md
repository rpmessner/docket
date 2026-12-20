## Summary

Tickets: docket-xg4.34
Design: docket-xg4.34 docket-q-dd45f05d1b674a87 aa28b294e6de11e8a01793378bdc3764d6532cd42084aa76f1269c4f292ffde0 One line
Visual change: docket-xg4.34/dark-658: at 658 the footer stays one row; Herdr and slot status read as whole phrases, never cut mid-word (dark).
Visual change: docket-xg4.34/light-658: the same in light.
Visual change: docket-xg4.34/dark-900: at 900 Check-ins and slot status show in full; Herdr keeps its short label.
Visual change: docket-xg4.34/dark-1198-long: at 1198 a long Herdr message shows in full, with where docket looked for hc (dark).
Visual change: docket-xg4.34/light-1198-long: the same in light.

When Herdr is unavailable, the footer measures its labels with the real font and controls and uses the longest whole-word version that fits on one row. Full text is in each tooltip.

```diff
 footer, Herdr unavailable, narrow
-  labels shrink together and cut mid-word
+  longest whole-word label set that fits; full text in tooltips
 footer, any other state (connected, covered, ended, launch)
   unchanged
```

## Evidence

Made-up data, native window in headless Sway.

Captured: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc 04547d4c11531312528fe4cb91a586c667d4811d

| Change | Before | After |
| --- | --- | --- |
| docket-xg4.34/dark-658 | ![before](https://github.com/rpmessner/docket/blob/1d45dc3a1229d2d8dec746a580974e0629420673/docket-xg4.34/dark-658/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/1d45dc3a1229d2d8dec746a580974e0629420673/docket-xg4.34/dark-658/after.png?raw=true) |
| docket-xg4.34/light-658 | ![before](https://github.com/rpmessner/docket/blob/1d45dc3a1229d2d8dec746a580974e0629420673/docket-xg4.34/light-658/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/1d45dc3a1229d2d8dec746a580974e0629420673/docket-xg4.34/light-658/after.png?raw=true) |
| docket-xg4.34/dark-900 | ![before](https://github.com/rpmessner/docket/blob/1d45dc3a1229d2d8dec746a580974e0629420673/docket-xg4.34/dark-900/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/1d45dc3a1229d2d8dec746a580974e0629420673/docket-xg4.34/dark-900/after.png?raw=true) |
| docket-xg4.34/dark-1198-long | ![before](https://github.com/rpmessner/docket/blob/1d45dc3a1229d2d8dec746a580974e0629420673/docket-xg4.34/dark-1198-long/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/1d45dc3a1229d2d8dec746a580974e0629420673/docket-xg4.34/dark-1198-long/after.png?raw=true) |
| docket-xg4.34/light-1198-long | ![before](https://github.com/rpmessner/docket/blob/1d45dc3a1229d2d8dec746a580974e0629420673/docket-xg4.34/light-1198-long/before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/1d45dc3a1229d2d8dec746a580974e0629420673/docket-xg4.34/light-1198-long/after.png?raw=true) |

When everything already fits (1198), nothing changes: zero differing pixels in the footer, dark and light.

- **Before:** `one_line_footer_fits_whole_labels` failed on the tip: the 478 px Herdr message got a 220 px box at 658.
  **After:** the 658 footers match the picked pictures pixel for pixel in both themes; at 480 both statuses still show whole words and stay selectable; at 240 the slot status moves to the existing Limit tooltip.
- The first gate caught six regressions in other footer states (live, covered, ended, launch); they're restored, and 36 focused footer and coordinator tests pass.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at 04547d4c on base 9d4c274f.

## Merge Danger

**Door:** two-way

**Blast Radius:** footer

Only the Herdr-unavailable footer changes; slot allocation and limits are untouched.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
