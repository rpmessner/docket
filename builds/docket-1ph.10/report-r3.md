# docket-1ph.10: Recapture after merging main

Captured: 679b574191c8939b34a607dca786712578865c73 9e14ea0197b29abd152b89266b13f3c54660df04

Merged cached `origin/main` with the required title and no conflicts. No code edits. Replaced all 14 PNGs in [the manifest](evidence/manifest.json), including the uncertain Go extra. Both binaries built successfully. The unchanged capture script used the made-up Atlas data, stub transport, private headless Sway, and original widths, themes, and crop bounds. All manifest files match the freshly captured crops. No capture processes remain.

## Pixel comparison against accepted After

| Crop | `magick compare -metric AE` | Pixels with any changed channel | Cause |
| --- | ---: | ---: | --- |
| `single-1198-dark` | 0 | 0 | None |
| `mixed-1198-dark` | 8.97255 | 57 | `12-22` → `12-23` on the ordinary question; not main |
| `single-658-light` | 0 | 0 | None |
| `mixed-658-light` | 8.8549 | 57 | `12-22` → `12-23` on the ordinary question; not main |
| `tooltip-1198-dark` | 0 | 0 | None |
| `tooltip-658-light` | 0 | 0 | None |
| `uncertain-1198-dark` (extra) | 0 | 0 | None |

All changed pixels are in the final date digit's antialiased glyph: crop coordinates x=173–179, y=261–270 in dark; x=498–504, y=251–260 in light. The fixture creates the ordinary question at capture time. The same date change appears in both new Before crops, confirming it is not a change to the picked design. All other Before crops are also pixel-identical to their prior versions.

## Review notes

- **Standards:** The merge has no manual resolution. `git diff --check` against the new main is clean. Against the brief's older base it flags a Markdown line break in `builds/docket-p9m.19.15/report.md:29`; the old-base-to-main diff reports the same line. No edits made to main's documents. `docket check --json`: valid, zero errors, 27 warnings.
- **Spec:** Inspected all fresh crops. Single still goes from empty and count 0 to the priority row and count 1; mixed goes from 1 to 2 and retains the ordinary question. Both tooltips keep the coordinator line and add the Resend instruction. The uncertain extra still has Open decision, not Resend. No visual change beyond the fixture date.
- **Risk:** No recapture code changes to review for persistence, wire format, public APIs, shared configuration, or concurrency. The captures verify appearance, not live retry behavior. No owner window or live Herdr transport was used.

## Try it

Open the new `after-mixed-1198-dark.png` and `after-tooltip-1198-dark.png` from the manifest. For a local replay, in the build worktree run `python3 .pi/delivery-capture.py .pi/r3/docket-after .pi/delivery-pointer .pi/r3/try-mixed 1198 dark mixed` and open `.pi/r3/try-mixed/desk.png`. Expect **All decisions · 2**, with **Resend** above the ordinary question. This native fixture needs no preview unit, URL, database, walkthrough, or recording.

## Gate

Not run, as instructed for this round; publish owns the gate. Nothing pushed. Build terminals `t77h` and `t77p` and capture terminals `t77n` and `t77s` all exited 0. No child agent sessions were started.
