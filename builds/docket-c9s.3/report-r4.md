# Work approvals: recapture on current main

Merged cached `origin/main` with the requested title and no conflicts. No product code edits, push, or PR. The worktree is clean.

## Evidence

Captured: 679b574191c8939b34a607dca786712578865c73 c42c452cd42721b4c7faac9fcb2a75947217876e

Replaced `builds/docket-c9s.3/evidence/manifest.json` and all 11 listed PNGs. Both revisions were built offline in `t78r` (exit 0). The unchanged `.pi/capture-context.py` ran in private headless Sway in `t78x` (exit 0), with the accepted relay fixture, widths, themes, and crop geometry. The script checked the scratch repo and Work approvals screen before capture. The recorded Sway and Docket PIDs are gone; no test-agent sessions were started.

## After pixel comparison

`magick compare -metric AE` compared each recaptured After and extra against its previously accepted crop, then checked the copies in the evidence folder. Every comparison exited 0. There are no differing pixels to explain: main's changes had no visible effect in these crops. The four recaptured Before crops also each scored 0 against their previous counterparts.

| After crop | Differing pixels | Caused by main? |
| --- | ---: | --- |
| `rows-1198-dark-after.png` | 0 | No |
| `rows-658-light-after.png` | 0 | No |
| `proposal-1198-dark-after.png` | 0 | No |
| `proposal-658-light-after.png` | 0 | No |
| `standalone-658-light.png` | 0 | No |
| `long-1198-dark.png` | 0 | No |
| `long-658-light.png` | 0 | No |

## Review notes

- **Standards:** The diff against current main still adds a read-only window projection rather than a new workflow. `git diff 679b574191c8939b34a607dca786712578865c73...HEAD --check` passed. `docket check` found no errors (28 advisory warnings). No new findings.
- **Spec:** All four approved views and three extras match the accepted After pixels exactly. Both expanded crops still show the context above the full-width proposal answers. Approval actions and live pairing were not exercised in this recapture round; no new behavior was added.
- **Risk:** The feature diff adds no persistence, wire format, public API, shared config, or concurrency changes. The merge adds no pixel drift in the supplied states. No final gate was run, per the round brief; publish runs it.

Follow-ups remain: a read-only queue forecast that does not imply a reservation, and provenance that records who raised the work, when, and from what source.

## Try it

From the build worktree, run the narrow light capture and open `.pi/capture/proposal-658-light-after.png`. The **Stop duplicate webhook retries** row shows the aligned facts above the full proposal. This is a native fixture; the command seeds a temporary ticket repo and closes the window. No preview unit, URL, database, browser walkthrough, or video applies.

```sh
python3 .pi/capture-context.py .pi/recapture-r4/after-docket after 658 .pi/click --tab 510 136 --tab 440 337 --tab 575 185 --proposal 39 428
```
