# docket-p9m.22: screenshot recapture

Captured: d1d3a1c422bf105c9dd77117cd6b3c0012752c4c d34b0ce91509d25efae5523aff7682805a53467f

Merged cached `origin/main` with the requested title and no conflicts. `git merge-tree --write-tree HEAD^1 HEAD^2` matched the committed tree. No product edits or push. Replaced all six PNGs and rewrote the unchanged manifest in `builds/docket-p9m.22/evidence/`.

## Pixel comparison with the accepted After

| Change | Capture | Dimensions | Differing pixels (AE) | Caused by main? |
| --- | --- | --- | ---: | --- |
| `docket-p9m.22/list-1198-dark` | `after-1198-dark.png` | 1198 × 432 | 0 | No |
| `docket-p9m.22/list-1198-dark` | `after-states.png` | 1198 × 796 | 0 | No |
| `docket-p9m.22/list-658-light` | `after-658-light.png` | 658 × 424 | 0 | No |
| `docket-p9m.22/list-658-light` | `after-long.png` | 658 × 840 | 0 | No |

There are no differing pixels to explain and no new deviation from the owner's pick. Both Before images also returned AE 0 against round 5.

## Evidence

Exported both SHAs and used the same Atlas fixture and byte-identical `capture.py` in private headless Sway. The first Before build could not import the Atlas test fixture; I restored the same test-only fixture wiring used in round 5 in the scratch export and reran both sides. Cargo reported fresh compilations (`fresh: false` in the artifact records) from the intended Before and After source directories. `magick compare -metric AE` exited 0 for all six images. Each manifest entry byte-matches the corresponding new capture. The long list shows `38 waiting · 40 open on GitHub` with both GitHub groups below the fold.

Capture terminals `t7ky` and `t7m0` exited. No scratch Sway or fixture process remains, and no test agents were launched. `git diff --check origin/main...HEAD` passed, the worktree is clean, and `docket check` returned valid with zero errors and ten claimed-ticket warnings. Per the recapture brief, no final gate ran; publish owns it.

## Try it

Open **Review desk → Pull requests** in the native window. An unrecorded or off-target pull appears below the waiting rows with its target, a reason, and **Open on GitHub**. Open a waiting row to find Approve in its reader. No browser preview, walkthrough, database, or recording applies to this recapture.

## Review notes

- **Standards:** Checked the round against its brief base and isolated the ticket diff against current main. The round is a clean automatic merge with no new window code, lint exceptions, or protected edits. No Critical or Important findings.
- **Spec:** Both manifest keys and both extra states were recaptured and inspected. The two groups, reasons, buttons, and counts are unchanged from the accepted evidence. Live GitHub actions and macOS were not checked.
- **Risk:** Main brought slot model and CLI changes, not window or pull approval changes. No ticket-side persistence, wire format, public API, shared config, or concurrency changes this round. Integration coverage of main's changes is left to the publish gate.
