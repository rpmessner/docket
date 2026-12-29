# docket-1ph.10: Recapture after merging main

Captured: 80a001c7fc96bca99fc5d637671fe9bf0a8140eb e00bd758995ce78e64b694474340bb6767e553cf

Merged cached `origin/main` with the required title and no conflicts. No manual code or ticket edits. Built both revisions and replaced all 14 PNGs and [the manifest](evidence/manifest.json), keeping every key and filename. The same capture script ran the made-up Atlas fixture in private headless Sway with the stub transport. Widths, themes, and crop bounds were unchanged. All 14 installed PNGs match the fresh crops byte for byte.

## Pixel comparison against the accepted After

| Crop | `magick compare -metric AE` | Changed pixels | Caused by main |
| --- | ---: | ---: | --- |
| `single-1198-dark` | 0 | 0 | No |
| `mixed-1198-dark` | 0 | 0 | No |
| `single-658-light` | 0 | 0 | No |
| `mixed-658-light` | 0 | 0 | No |
| `tooltip-1198-dark` | 0 | 0 | No |
| `tooltip-658-light` | 0 | 0 | No |
| `uncertain-1198-dark` (extra) | 0 | 0 | No |

Every comparison exited 0. There are no differing pixels to attribute. All seven Before crops are also pixel-identical to the previous round.

## Review notes

- **Standards:** The merge needed no manual resolution. No protected files changed in the ticket diff. `git diff --check` against current main is clean. Against the older brief base, the only findings are two Markdown hard breaks in `builds/docket-gi0/report-r2.md:13` and `builds/docket-p9m.19.15/report.md:29`. Both are also in the older-base-to-main diff. `docket check --json` reported valid, zero errors, and eight warnings.
- **Spec:** Inspected all fresh pairs against the accepted captures and checked the six pinned Priority row mockups. At both sizes, the single case goes from count 0 and the empty message to count 1 and a tinted Resend row. The mixed case goes from 1 to 2 and retains the ordinary question below the priority row. Both tooltips keep the coordinator line and name Resend on the Review desk. The uncertain Go extra keeps Open decision and does not offer Resend. No new visual change.
- **Risk:** The merge introduces no changes to persistence, wire formats, public APIs, shared configuration, or concurrency. Main's only product-source delta since the accepted round is test instrumentation on the separate sent-back pull request card. The fixture verified that each answer case recorded one undelivered notice through the stub; it did not exercise retry or live transport. No new retry, keyboard, or screen-reader tests ran in this recapture-only round.

## Try it

Open `evidence/after-mixed-1198-dark.png` and `evidence/after-tooltip-1198-dark.png`. For a local replay, run `python3 .pi/delivery-capture.py .pi/r5/docket-after .pi/delivery-pointer .pi/r5/try-mixed 1198 dark mixed` from the build worktree and open `.pi/r5/try-mixed/desk.png`. Expect **All decisions · 2**, with **Resend** above the ordinary question. The native fixture seeds its own scratch checkout; no preview unit, URL, database, walkthrough, or video applies.

## Gate and handoff

Not run in this round; publish owns the gate. Nothing pushed. Build terminal `t7hm` and capture terminal `t7hp` exited 0. All recorded Sway, window, and pointer PIDs exited. No owner window or live Herdr transport was used. No child agent sessions started. Remaining: publish and run its gate at the captured head.
