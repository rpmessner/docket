## Recapture

Captured: 679b574191c8939b34a607dca786712578865c73 a31b55cc8126f0e2de2a06ec0b3d65e73ae6f2f0

Merged cached `origin/main` without conflicts using the required commit title. No code edits beyond the merge. Replaced `evidence/manifest.json` and 24 PNGs under the same names. The manifest still lists `docket-1ph.12/one-picture` and `docket-1ph.12/several-pictures`, with the prose-only and no-picture states as extras.

The round-2 script ran unchanged except for its output directory. Both binaries used the same made-up Harbour Reports tickets, 409 px dark sidebar in a 1198 px window, and 658 px light window. The composite PNGs are 1063 × 521. Before (`t77x`) and After (`t782`) both exited 0 in private headless Sway. The After run opened the viewer from both controls in both themes and advanced to the second attachment in the several-picture case. All scratch window and Sway PIDs exited. No test agents were started.

An initial After attempt (`t780`) read the Before binary from the shared Cargo output and failed on `--picture`. It did not write any After images. The successful run used a dedicated Cargo target, checked `new --help` for `--picture`, then captured from that binary.

## Pixel differences from the accepted After

`magick compare -metric AE ACCEPTED.png RECAPTURED.png null:` returned exit 0 for all 12 comparisons. Counts are differing pixels.

| State | Dark crop | Light crop | Composite | Caused by main |
| --- | ---: | ---: | ---: | --- |
| `docket-1ph.12/one-picture` | 0 | 0 | 0 | No change |
| `docket-1ph.12/several-pictures` | 0 | 0 | 0 | No change |
| Prose-only path (extra) | 0 | 0 | 0 | No change |
| No picture (extra) | 0 | 0 | 0 | No change |

There were no differing pixels to explain. The four Before composites also match their prior captures at AE 0. The files in `evidence/` match the fresh staging captures byte-for-byte; all manifest entries resolve.

## Review notes

- **Standards:** The merge was automatic, with no manual resolution or edits to the reviewed implementation. No protected files in the feature diff against current main. `git diff --check origin/main...HEAD` passed; the worktree is clean. `docket check --json` returned `valid: true`, zero errors, 28 warnings. No new findings.
- **Spec:** Both selected cases and both extras are pixel-identical to the accepted build. The fresh local viewer checks passed. No visual scope change or new finding.
- **Risk:** The merge made no new feature-side persistence or wire changes. Fresh capture exercised local attachment filing and reads from the ignored evidence directory. Paired reads were not rerun in this recapture; their prior verification is in `report-r2.md`. No new findings.

## Try it

Native desktop only. There is no preview unit, owner, URL, database, walkthrough or recording for this recapture. See `report-r2.md` for the existing instructions to try the Go card and viewer.

## Gate

Not run this round, as instructed. Publication runs the gate at the merged SHA. No push or PR.
