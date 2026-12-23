# Pictures range label: recapture after merging main

Captured: 679b574191c8939b34a607dca786712578865c73 552a1904b947a7c7253869bfeb8e132511347129

Merged cached `origin/main` cleanly at `552a1904b947a7c7253869bfeb8e132511347129`. No product edits in this round. Replaced all eight PNGs and [the manifest](evidence/manifest.json). Before is current main; After is the merged head. Both used the same capture script, made-up ten-row fixture, themes, and crops in private headless Sway. The fixture did not override the range calculation.

Visual change: docket-xg4.45/end-658-light: The footer changes from Showing 7–10 of 10 to Showing 8–10 of 10.
Visual change: docket-xg4.45/middle-658-light: The footer still reads Showing 4–7 of 10 with both edge cards partly visible.
Visual change: docket-xg4.45/end-1198-dark: The footer changes from Showing 7–10 of 10 to Showing 8–10 of 10.
Visual change: docket-xg4.45/middle-1198-dark: The footer still reads Showing 4–7 of 10 with both edge cards partly visible.

## Differing pixels

`magick compare -metric AE` compared each recapture with the previous accepted capture and with the owner's picked image, read from the exact cached `pr-assets` blob named by the design question.

| Change | Crop | Before vs. previous Before | After vs. accepted After | Before vs. picked Before | After vs. picked After |
| --- | --- | ---: | ---: | ---: | ---: |
| `end-658-light` | 658×823 | 0 | 0 | 0 | 0 |
| `middle-658-light` | 658×823 | 0 | 0 | 0 | 0 |
| `end-1198-dark` | 1198×895 | 0 | 0 | 0 | 0 |
| `middle-1198-dark` | 1198×895 | 0 | 0 | 0 | 0 |

Main introduced no differing pixels in any crop. Within the new Before/After pairs, only the end labels differ: the first digit changes from `7` to `8`, and the text after it shifts with the digit width. The differences are confined to `66x12+75+797` in light mode and `66x12+75+869` in dark mode. Both middle pairs are pixel-identical.

## Review notes

**Standards:** No Critical or Important findings. `git diff --check` passed against `ee315abde84c1a911913ab500533006d19424a64`. The merge did not alter the accepted window code. The identical capture hooks were applied only to ignored source snapshots; no fixture entered the merge.

**Spec:** No Critical or Important findings. The native captures show the selected range at both widths and preserve the wording, layout, and visible cards. The previously reviewed gutter-boundary regression tests are unchanged; they were not rerun in this recapture round.

**Risk:** No new findings from the integration. A tree diff shows all files outside the accepted window change and its tests are identical to current `origin/main`; the upstream persistence and gate-slot changes were not re-audited. The native captures confirm no change to the approved Pictures appearance.

Capture terminal `t78w` exited 0. All eight destination PNGs match the staged captures byte for byte, and the manifest names eight distinct files. No private Sway or Docket capture process remains. The instrumented binary was removed from the worktree target. No test agents were started. Finished capture terminals: `t78b`, `t78m`, `t78w`.

**Gate:** Not run, per the round brief. Publication runs it at the merged head. Nothing was pushed.

## Try it

Open [narrow Before](evidence/end-658-light-before.png), then [narrow After](evidence/end-658-light-after.png). Rows 8–10 are on screen in both; the footer is the only change. Open [wide middle After](evidence/middle-1198-dark-after.png) to see the footer count both clipped cards.

This is a native window check. There is no preview unit, browser URL, database, walkthrough JSON, or browser video. The in-memory fixture and private Sway capture produced the eight PNGs above.
