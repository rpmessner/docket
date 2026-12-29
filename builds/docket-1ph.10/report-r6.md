# docket-1ph.10: Recapture after merging main

Captured: d1d3a1c422bf105c9dd77117cd6b3c0012752c4c 777eb31dcaa3ace942123c5ff81a90f7b3dcbacb

Merged cached `origin/main` with the required title and no conflicts. No manual product or ticket edits. Built both revisions and replaced all 14 PNGs and [the manifest](evidence/manifest.json), keeping every key and filename. The same capture script ran the made-up Atlas fixture in private headless Sway with stubbed transport, at the same sizes, themes, and crop bounds. All 14 installed PNGs match the fresh crops byte for byte.

## Pixel comparison against the accepted After

| Crop | `magick compare -metric AE` | Caused by main |
| --- | ---: | --- |
| `single-1198-dark` | 0 | No |
| `mixed-1198-dark` | 0 | No |
| `single-658-light` | 0 | No |
| `mixed-658-light` | 0 | No |
| `tooltip-1198-dark` | 0 | No |
| `tooltip-658-light` | 0 | No |
| `uncertain-1198-dark` (extra) | 0 | No |

All seven comparisons exited 0. No pixels changed, so none can be attributed to main. All seven Before crops are also pixel-identical to the previous round.

## Review notes

- **Standards:** No conflict resolution, protected-file changes in the ticket diff, or new whitespace findings. `git diff --check HEAD^2...HEAD` passed. The older brief-base diff still flags two Markdown hard breaks, in `builds/docket-gi0/report-r2.md:13` and `builds/docket-p9m.19.15/report.md:29`, both inherited from main. `docket check --json` reported valid, zero errors and ten warnings.
- **Spec:** Both single-answer captures show count 1, a tinted priority row and Resend instead of the empty message. Both mixed captures show count 2 and keep the ordinary question below the priority row. Both tooltips retain the coordinator line and name Resend on the Review desk. The uncertain Go extra still offers Open decision, not Resend. No change from the accepted captures.
- **Risk:** The merge adds main's slot-capacity changes, but does not change any window source relative to the accepted branch. In the running app, all eight answer scenarios reached exactly one undelivered answer after the stub refused the notice. No live delivery, retry, keyboard, or screen-reader checks ran in this recapture-only round.

## Try it

Open [the mixed Review desk](evidence/after-mixed-1198-dark.png) and [the project tooltip](evidence/after-tooltip-1198-dark.png). To replay locally, run `python3 .pi/delivery-capture.py .pi/r6/docket-after .pi/delivery-pointer .pi/r6/try-mixed 1198 dark mixed` from the build worktree, then open `.pi/r6/try-mixed/desk.png`. Expect **All decisions · 2** with **Resend** above the ordinary question. The native fixture seeds a private scratch checkout; no preview unit, URL, database, walkthrough, or video applies.

## Gate and handoff

No gate run in this round; publish owns the gate. Nothing pushed. Build terminal `t7kv` and capture terminal `t7kx` exited 0. All 24 recorded capture PIDs exited, and no delivery scratch window was open in Hyprland. No owner window, live Herdr transport, or child agent session was used. Remaining: publish and run its gate at the captured head.
