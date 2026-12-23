# Work approvals: recapture on current main

Merged cached `origin/main` with the requested title and no conflicts. No product edits, push, or PR update. The build worktree is clean.

## Evidence

Captured: d1d3a1c422bf105c9dd77117cd6b3c0012752c4c e56e2dc0847393e29c14b9796592499a2001fe77

Replaced the manifest and all 11 PNGs in `builds/docket-c9s.3/evidence/`. The manifest keys and file names, invented Relay data, widths, themes, and crop bounds are unchanged. Verified each evidence file byte for byte against the candidate or, for the unchanged manifest, the saved original. Both revisions built offline with separate Cargo build directories (`t7m1`, exit 0); the binaries differ from each other and from their previous-round counterparts. The existing `.pi/capture-context.py` verified the window size, fixture repo, and Work approvals screen in private headless Sway (`t7m2`, exit 0). All recorded scratch PIDs are gone. No test agents were started.

## After pixel comparison

`magick compare -metric AE` exited 0 on each crop. There are no differing pixels to attribute to main. All four Before crops also match their previous versions pixel for pixel.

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

- **Standards:** No new findings in the feature. The merge did not edit its Go modules. `git diff --check origin/main...HEAD` passed; the older brief base includes two trailing-space lines in unrelated reports inherited from main. Offline `docket check` reported valid, zero errors, nine advisories.
- **Spec:** All four Compact lines views and all extras match the accepted pixels. The recapture did not exercise Approve, Keep, Move, or live pairing.
- **Risk:** This round makes no feature changes to persistence, wire formats, public APIs, shared config, or concurrency. The new main changes slot counting and admission for first jobs and jobs after a design pick; they made no visible difference in the fixture. This is not verification of live slot transitions. No gate or test suite rerun; publish runs the gate.

Follow-ups already filed: `docket-c9s.6` (read-only queue forecast) and `docket-c9s.7` (who raised the work, when, and from what source). No remaining recapture work.

## Try it

Open `builds/docket-c9s.3/evidence/proposal-658-light-after.png` and look for the aligned facts above the full-width answers on **Stop duplicate webhook retries**. To reproduce the capture from the build worktree, run:

```sh
python3 .pi/capture-context.py .pi/recapture-r7/after-docket after 658 .pi/click --tab 510 182 --tab 440 390 --tab 575 228 --proposal 39 471
```

The script creates and seeds a temporary repo, captures the native window, and closes it. There is no preview unit, URL, database, browser walkthrough, or video.
