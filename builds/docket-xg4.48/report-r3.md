## Summary

Recapture only. Merged cached `origin/main` into the reviewed build with `chore(docket-xg4.48): merge main into fix/docket-xg4.48-backlog-muted`. The merge was clean; no ticket conflict and no product edits. All four image pairs now show only the Graph content from count chips through the legend.

## Evidence

Captured: d1d3a1c422bf105c9dd77117cd6b3c0012752c4c e3f22975c0c3b3168956fb96b06ba029b749270c

The [manifest](evidence/manifest.json) retains the same four keys and absolute filenames. The capture script from round 2 ran in private headless Sway with the same made-up tickets, 1198 px dark and 658 px light windows, and a `launcher.json` seeded only in the disposable fixture home. Each Before and After uses the same crop: `662x528+15+140` in dark and `612x453+8+184` in light. No top bar, tabs, Review desk or footer are shown.

| Change | Before | After |
| --- | --- | --- |
| `backlog-and-blocked-1198-dark` | [before](evidence/backlog-and-blocked-1198-dark/before.png) | [after](evidence/backlog-and-blocked-1198-dark/after.png) |
| `backlog-and-blocked-658-light` | [before](evidence/backlog-and-blocked-658-light/before.png) | [after](evidence/backlog-and-blocked-658-light/after.png) |
| `blocker-wins-1198-dark` | [before](evidence/blocker-wins-1198-dark/before.png) | [after](evidence/blocker-wins-1198-dark/after.png) |
| `blocker-wins-658-light` | [before](evidence/blocker-wins-658-light/before.png) | [after](evidence/blocker-wins-658-light/after.png) |

The Before binary came from a Git archive of the merge's second parent. The After binary came from the merged worktree, in a separate Cargo target directory. A first shared-target attempt selected the Before executable for After and was discarded before replacing any evidence. Both final binaries built successfully. Copied PNGs were verified byte-for-byte against the staged crops. Capture terminals `t7m7` and `t7m8` and all private windows and compositors exited. No child agents ran.

## Pixel differences from the accepted After

Each row compares the new After with the same crop of the previously accepted After. `magick compare -metric AE` output is listed as emitted. A separate zero-threshold RGB difference mask counted the pixels that changed and located them in just two 11×11 boxes: the **Building** spinner in the count row and the **Building** spinner in the legend.

| Change | AE (normalized) | Exact changed pixels: count row + legend | Caused by main? |
| --- | ---: | ---: | --- |
| `backlog-and-blocked-1198-dark` | 13.8013 (0.0000394847) | 58 + 58 | No |
| `backlog-and-blocked-658-light` | 11.4902 (0.0000414455) | 50 + 52 | No |
| `blocker-wins-1198-dark` | 10.5856 (0.0000302848) | 54 + 54 | No |
| `blocker-wins-658-light` | 10.5817 (0.0000381686) | 58 + 57 | No |

The existing spinner was captured at a different point in its rotation. Every pixel outside those two glyphs matched, including the muted cards, red blockers, arrows, counts and other legend entries. No visual change beyond the owner's pick. Accepted originals, matching crops and difference images are retained under `target/recapture-r3/cropped/` in the build worktree.

## Try it

Run `target/recapture-r3/head-target/debug/docket ui` from the build worktree. On **Tickets → Graph**, open an epic with deferred work. At readable zoom a deferred card with no open blocker says **Backlog** beside a muted stack; a deferred card with an open blocker stays red. This native capture round has no running preview unit, URL, database or browser walkthrough.

## Review notes

- **Standards:** No open findings. Exact merge title and parents verified. The stable patch ID of the reviewed change is `22faa66e0c8dce7c1b8c2d395fe75cc48dcffc5a` both before and after the merge. `git diff --check` passed and the worktree is clean.
- **Spec:** No open findings. All four named comparisons use the approved fixture and show unchanged product output versus the accepted After, apart from the existing spinner phase. The manifest points to the final crops.
- **Risk:** No new API, persistence or wire changes beyond the reviewed build. Main brought CLI and core slot-reading changes, not Graph rendering changes. The original red/green tests and passing build gate are in [report-r2.md](report-r2.md). `docket check` reported valid with no errors. No gate was run in this round, as requested; publish owns the gate for `e3f22975c0c3b3168956fb96b06ba029b749270c`. Nothing was pushed.
