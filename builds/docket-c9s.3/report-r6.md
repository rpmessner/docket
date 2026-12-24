# Work approvals: recapture on current main

Merged cached `origin/main` with the requested title and no conflicts. No product edits, push, or PR update. The worktree is clean.

## Evidence

Captured: 80a001c7fc96bca99fc5d637671fe9bf0a8140eb dedbcbabbf638c9a4e0a2f5b0001be7b81671594

Overwrote the manifest and all 11 PNGs in `builds/docket-c9s.3/evidence/`, keeping the same keys, names, invented Relay data, widths, themes, and crops. Verified each published-folder PNG against its recaptured file byte for byte. Both revisions built offline, and `.pi/capture-context.py` checked the private Sway window dimensions, fixture repo, and Work approvals screen before capturing. No scratch window or test-agent session remains.

The initial shared Cargo cache returned the Before executable for both revisions. I discarded that capture, rebuilt After with an isolated Cargo build directory, confirmed the binaries differed, and reran the capture script. The isolated build and recapture terminal `t7h6` exited 0.

## After pixel comparison

`magick compare -metric AE` exited 0 for every accepted After and extra against its recapture. No pixels changed; main's changes had no visible effect in these crops. All four Before crops also matched their previous versions exactly.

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

- **Standards:** No new feature findings. The merge adds no edits to the feature's Go modules. `git diff --check` against current main passed. The older brief base's diff includes two trailing-space lines in unrelated reports inherited from main. Offline `docket check`: valid, zero errors, seven advisories.
- **Spec:** The four Compact lines views and all extras match the accepted pixels. The narrow expanded proposal retains full-width answers, and the long values wrap. Approval actions and live pairing were not re-exercised in this recapture-only round.
- **Risk:** No new persistence, wire format, public API, shared config, or concurrency changes. Main's production-code delta touches Pull requests send-back hit markers, not Work approvals. No gate or test suite rerun, as instructed; publish runs the gate.

Follow-ups already filed: `docket-c9s.6` (read-only queue forecast, not a reservation) and `docket-c9s.7` (record who raised work, when, and from what source).

## Try it

From the build worktree, run this private native fixture and open `.pi/capture/proposal-658-light-after.png`. Look for aligned facts above the full-width answers on **Stop duplicate webhook retries**. The script seeds the temporary repo and closes the window; there is no preview unit, URL, database, browser walkthrough, or video.

```sh
python3 .pi/capture-context.py .pi/recapture-r6/after-docket after 658 .pi/click --tab 510 182 --tab 440 390 --tab 575 228 --proposal 39 471
```
