# docket-c9s.4 — Recapture against current main

Captured: 679b574191c8939b34a607dca786712578865c73 0090c626651579bd00c2981eee6ca50f205c3935

Merged cached `origin/main` locally with the requested title and no conflicts. No code edits or push. Replaced all 12 PNGs and rewrote [manifest.json](evidence/manifest.json) with the same six keys and filenames. Verified the destination files against the staged captures.

Both binaries built successfully with the specified cargo limits. Captures used the same script, fake Herdr, Atlas data, private headless Sway, 1198 px dark and 658 px light windows, and original crop geometry. Both stale presses issued no focus command. Build/capture terminals `t77f`, `t77j`, `t77k`, `t77r`, and animation-control terminal `t77t` exited 0; no scratch compositor, window, or runtime directory remains.

## Pixel comparison: accepted After vs recaptured After

`magick compare -metric AE` (ImageMagick 7.1.2-36) reports the first numeric column. The second numeric column counts exact 8-bit RGBA pixel differences. All differences are inside the existing animated Building indicators; none came from main. A second capture of the exact same merged binary reproduced differences in only those same indicators: 186 pixels on dark Board, 96 on light Board, and 200 on dark Graph. The timed rotation in `crates/docket-window/src/theme/widgets.rs` was unchanged by the merge. The shortcut, machine label, ended notice, and surrounding static pixels are unchanged from the accepted After images.

| Change | AE | Changed pixels | Explanation | Caused by main? |
| --- | ---: | ---: | --- | --- |
| `building-dark` | 10.2497 | 168 | 56 each in the Building lane header, local card, and remote card spinner. | No |
| `building-light` | 23.817 | 162 | 54 each in the Building lane header, local card, and remote card spinner. | No |
| `ended-dark` | 0 | 0 | Pixel-identical. | No |
| `ended-light` | 0 | 0 | Pixel-identical. | No |
| `graph-dark` | 9.78693 | 284 | 134 in the local card spinner and 150 in the remote card spinner. | No |
| `approvals-light` | 0 | 0 | Pixel-identical. | No |

## Review notes

- **Standards:** The local merge did not change the shortcut machine or the captured UI code. `git diff --check origin/main...HEAD` passed. No new findings.
- **Spec:** Inspected all six pairs. Card controls and copy still match the accepted Card shortcut; no visual difference outside existing animation. Keyboard reach remains docket-c9s.9, as in the accepted review.
- **Risk:** Fresh headless stale presses exercised the shipped window with fake Herdr; no focus command was sent. No new persistence, wire, or concurrency behavior was introduced by this recapture. Live desktop focus was not rerun.
- **Gate:** Not run this round, per brief; publish runs it. `docket check` reported no errors and existing ticket warnings.

## Try it

In the installed build, click the trailing terminal icon on a ticket with a live local build in Board, Work approvals, or readable Graph. Herdr should focus that terminal without opening the ticket reader. A remote build shows its machine name instead. This was an evidence-only native round; no preview unit, URL, database, walkthrough, or recording was started.
