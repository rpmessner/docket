# docket-el0 round 5: Mac capture evidence and publication

## What the Mac captured

The owner allowed these six crops off work_mac under `docket-q-8a17e4c89a665d30`. `builds/docket-el0/evidence/manifest.json` now names the three pairs in `evidence/mac/`. I opened all six images and checked that the manifest paths are absolute, resolve to the supplied files, and contain 240 × 216 PNGs.

| Change | Before | After |
| --- | --- | --- |
| `dock-badge-3` | No badge | Red badge `3` |
| `dock-badge-99-plus` | No badge | Red badge `99+` |
| `dock-badge-cleared` | No badge | No badge, byte-identical to before |

The crops show the Docket icon and its immediate background. A tiny gray mark is visible at the far left edge, but no other app is identifiable. `capture-notes.txt` records dark appearance, baseline `9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc`, and head `ae18d2545c90f1b8773d2d557a60d3beb72d34ba`. Command-Tab was not checked. The three Dock pairs are real behavioral evidence, but they are not captures of the current integration pair.

## What the publisher accepts

In `closeout.py`, `prepare_pictures` attaches optional `extra` images under the corresponding change. It does not give extras a different `Captured:` provenance rule. For a Specified change, `check_captures` uses the manifest keys as the visual changes and requires Before/After coverage for every key. It requires the exact `Captured: <selected target> <capture head>` line. `check_publish` derives that head from the build checkout, apart from its own pending retry record. After the merge, `write_documents` refuses to carry a capture when the tree differs outside the permitted document paths. `push` also refuses a moved target for a marked visual build.

The current cached target is `b6c30477891ab8c4b84c2d69c0cd3ee0dfb21034`, not the Mac baseline. Its delta from `ebe4d3b2` includes Rust code, so it does not qualify for the document-only carry. No Mac-only exception appeared in this path. A Linux window pair would show no Dock badge and therefore cannot stand in for the change. Putting the real Mac comparisons under `extra` would not resolve that mismatch. Do not relabel the six crops with a newer `Captured:` pair.

## Smallest supported publication plan

1. Keep the six crops and their original provenance as historical evidence. Do not publish yet.
2. If the coordinator and owner authorize one final Mac run and transfer, pin the current integration tip and merge it into the capture branch before the run. Let the capture script accept the exact baseline SHA instead of its fixed `9d4c274f` default. Capture only the same three Dock pairs against the frozen target and the actual merged head.
3. Publish while those revisions still match. Use the real `Captured:` pair in `pr.md`. The publisher can then carry its own build document commit. If another run cannot be approved, keep the ticket blocked on an explicit evidence-policy decision rather than substitute Linux pictures.

I did not merge, recapture, run `publish`, or change `pr.md`. HEAD remains `ae18d2545c90f1b8773d2d557a60d3beb72d34ba`. No product files changed in this round, and no new product gate ran. `docket check` returned `valid: true`.

## Try it

The Mac evidence confirms the Dock shows `3`, caps at `99+`, and clears at zero at the captured head. The final-pair Mac run and the separate attended Command-Tab check remain pending. There is no browser preview or recording.
