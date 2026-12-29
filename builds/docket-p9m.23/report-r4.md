## What changed

Merged cached `origin/main` with the requested title. No product edits or conflict resolutions. Replaced the four Before/After pairs and rewrote `evidence/manifest.json` with the same keys and filenames.

Captured: 679b574191c8939b34a607dca786712578865c73 41a3e0059136fb97e84ba44123d244208de0aa30

## After versus accepted round 3

| Change | `magick compare -metric AE` | Different pixels | Difference bounds (card origin) | Caused by main? |
| --- | ---: | ---: | --- | --- |
| `automatic-1198-dark` | 12.5007 | 61 | `7x10+138+73` | No |
| `owner-1198-dark` | 12.5007 | 61 | `7x10+233+73` | No |
| `automatic-658-light` | 12.085 | 61 | `7x10+138+73` | No |
| `owner-658-light` | 12.085 | 61 | `7x10+233+73` | No |

The raw AE readings are from ImageMagick; a thresholded RGB difference mask gives the exact pixel count and bounds. Every changed pixel belongs to the `3` → `4` digit in the existing PR age label. The same `createdAt` fixture date (Dec 19) was three calendar days old in round 3 and four in round 4. Each Before has the same difference mask bounds and pixel count. Main did not change the age calculation, and nothing outside that digit changed in any After crop. The picked Requirements row, Pictures, and disabled approval still match the accepted review.

## Evidence

- Used the same capture script, fictional tickets, 1198 px dark and 658 px light windows, and unscaled card crops. Before and After used separate build targets and private headless Sway. Both ordinary controls were pixel-identical across revisions.
- `t788` exited 0. All four app PIDs exited and the runner removed the private runtimes. The first harness build (`t783`) failed on fixture visibility; a shared-target retry (`t787`) produced identical binaries and was discarded before replacing evidence. No child agents ran.
- Verified all eight installed PNGs byte-for-byte against the fresh crops. `docket check` found 0 errors and 27 warnings.

## Review notes

- **Standards:** Empty `git show --remerge-diff` and a clean worktree. The accepted patch and the new feature patch against `origin/main` have the same stable patch ID. `git diff --check origin/main...HEAD` passed. The broader brief-base comparison flags one pre-existing trailing-space line from main (`builds/docket-p9m.19.15/report.md:29`); left untouched.
- **Spec:** All four picked change keys recaptured. No new visible behavior or layout. The Mac incident was the already-delivered case, as recorded on the ticket: the oversized Before picture triggered an automatic send-back eight minutes before the click.
- **Risk:** No branch change to the core send-back lock, receipt format, or CLI; the accepted window patch is unchanged. This round checked rendered cards, not live delivery or the Mac installation.

## Try it

Open the four pairs listed in `evidence/manifest.json`. On each After card, look below the requirement chips for the receipt and beside disabled Approve on Local for “Already sent back / Needs new commit.” From the build worktree, `python3 .pi/sendback-capture.py before` and `python3 .pi/sendback-capture.py requirements` rerun the private native captures. No preview unit, database, browser recording, or walkthrough applies.

## Final gate

Not run, per the recapture brief. Publish runs it for the merged head. Nothing was pushed.
