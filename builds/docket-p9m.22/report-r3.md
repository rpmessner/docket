# docket-p9m.22 — recapture

Captured: 679b574191c8939b34a607dca786712578865c73 65e68d72446a8fab189d9122dbc6f092f6d72f56

Merged cached `origin/main` without conflicts using the required title, `chore(docket-p9m.22): merge main into feat/docket-p9m.22-open-prs`. No product edits. The build worktree is clean.

Replaced all six PNGs and rewrote `evidence/manifest.json` with the same two change keys and filenames. Both revisions were built from pinned source snapshots with the same test-only Atlas fixture and captured with `.pi/capture-open-pulls.py` in private headless Sway. The owner’s window was not used. Both fixture builds and captures exited 0. An initial After compile reused the Before binary through Cargo’s shared cache; it was discarded before capture. The explicit rebuild compiled the After source tree, and its binary listed the four branch-only route tests.

## After pixel comparison

`magick compare -metric AE` against the previously accepted After PNGs:

| Capture | Dimensions | Differing pixels | Caused by main? |
| --- | ---: | ---: | --- |
| `docket-p9m.22/list-1198-dark` | 1198 × 432 | 0 | No |
| `docket-p9m.22/list-658-light` | 658 × 424 | 0 | No |
| `after-long.png` | 658 × 840 | 0 | No |
| `after-states.png` | 1198 × 796 | 0 | No |

There are no differing pixels to explain. Both recaptured Before PNGs also returned AE 0 versus the previous Before PNGs. I inspected the new images against the owner’s Separate groups pick and the accepted build. The approved groups, reasons, and links are unchanged, as is the accepted build’s existing reader interaction for waiting rows. The long capture still shows `38 waiting · 40 open on GitHub` with both groups below the fold. I verified that the manifest’s six PNGs byte-match the staged recaptures.

## Try it

Open **Review desk → Pull requests** in the native window after installation. On a project with an off-target or unrecorded pull, look below the waiting rows for its branch, actual target, reason, and **Open on GitHub**. There is no browser preview or walkthrough for this native recapture.

## Review notes

- **Standards:** No findings. The ticket diff against current main stays in the window views and tests; it adds no state transitions or lint exceptions. `git diff --check` is clean, and `docket check` returned `valid: true` with unrelated warnings.
- **Spec:** No new visual differences or findings. Both design keys are present, with the same fixture, themes, widths, crops, and extra states. No live forge or browser handoff check was run in this round.
- **Risk:** No changes from this round to persistence, wire formats, public APIs, shared config, or concurrency. The window changes inherited from main concern forge collision evidence and refresh; the recapture shows no effect on this list. No scratch processes remain. Build terminals `t781`, `t784`, and `t786` exited; no test agents were launched.

No gate was run this round, as requested. Publication and its gate remain with the coordinator. Nothing was pushed.
