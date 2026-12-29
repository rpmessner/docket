# docket-p9m.22: screenshot recapture

Captured: 80a001c7fc96bca99fc5d637671fe9bf0a8140eb 2c0ee5ada71ff0f3a47a9946fa2d2b6ebfcc04ad

Merged cached `origin/main` with the requested title and no conflicts. The merge commit's tree matches a fresh automatic merge of its parents. No product edits or push. Replaced the six PNGs and rewrote the unchanged manifest in `builds/docket-p9m.22/evidence/`.

## Pixel comparison with the accepted After

| Change | Capture | Dimensions | Differing pixels (AE) | Caused by main? |
| --- | --- | --- | ---: | --- |
| `docket-p9m.22/list-1198-dark` | `after-1198-dark.png` | 1198 × 432 | 0 | No |
| `docket-p9m.22/list-1198-dark` | `after-states.png` | 1198 × 796 | 0 | No |
| `docket-p9m.22/list-658-light` | `after-658-light.png` | 658 × 424 | 0 | No |
| `docket-p9m.22/list-658-light` | `after-long.png` | 658 × 840 | 0 | No |

There are no differing pixels to explain. Main's incoming renderer diff adds test-only hit markers for the send-back receipt and buttons. No new visual deviation from the accepted build or the picked grouping. The two Before images also returned AE 0 against round 4 (1198 × 148 and 658 × 132).

## Evidence

Captured from exports of the two SHAs using the same Atlas fixture and byte-identical round-4 `capture.py`. The first After attempt reused the Before binary from Cargo's shared target cache. I discarded those images, required a fresh `docket-window` compile for After, and reran the unchanged capture script. `magick compare -metric AE` exited 0 for all six final images. All six files in the published-evidence directory byte-match the new captures. The long list shows `38 waiting · 40 open on GitHub` even though both groups are below the fold.

Only private headless Sway was used. Capture terminals `t7hc` and `t7hf` exited; no scratch Sway or fixture process remains. No test agents were launched. `docket check` returned `valid: true`, zero errors and seven warnings. The worktree is clean and `git diff --check 80a001c7...HEAD` passed. No final gate was run this round; publish owns it.

## Try it

In the native window, open **Review desk → Pull requests**. A project with an unrecorded or off-target pull should show it below the waiting rows, with the target, a reason and **Open on GitHub**. Open a waiting row to find Approve in its reader. No browser preview, walkthrough, database or recording applies to this recapture.

## Review notes

- **Standards:** Reviewed the merge against the brief base and isolated the ticket diff against current main. No manual resolution, new transition, lint exception or protected edit in this round. No Critical or Important findings.
- **Spec:** Both manifest keys and both extra states were recaptured and inspected. The accepted grouping, reasons, GitHub buttons and counts are unchanged. Live GitHub actions and macOS were not checked in this round.
- **Risk:** No new persistence, wire format, API, shared config, concurrency or approval-policy changes from this round. Discarded the stale capture before writing evidence; it is not in the manifest. Remaining work: coordinator publish and its gate.
