# Board card evidence recaptured after merging main

Captured: 679b574191c8939b34a607dca786712578865c73 2a52b5a03fed36b93ebfe6a94d662431201bf726

The merge was clean and added no code edits of its own. I replaced the six PNGs in [the manifest](evidence/manifest.json), using the accepted capture script, fictional Atlas fixture, sizes, themes, and crops. Private headless Sway rendered both revisions. The script checked the window PID, embedded source SHA, focused Board, and dimensions. All capture processes exited. The only Docket client on Hyprland had the normal runtime directory.

Visual change: docket-xg4.43/board-658-light: The title follows the ID without a blank row. Copy stays hidden at rest, and the atlas-1.8 ID stays lower than its neighbors as picked.
Visual change: docket-xg4.43/copy-revealed-658-light: Hover reveals Copy in the top row beside the status marks.
Visual change: docket-xg4.43/board-1198-dark: The wide layout stays unchanged. Before and After differ only inside the animated Building ring.

## Pixel differences

`magick compare -metric AE` compared each new After with the round 2 After saved before replacement and with the owner's pinned Beside marks pick. The RGB counts and bounds identify all changed pixels, at zero-based crop coordinates.

| Change | AE vs round 2 After | RGB pixels and bounds vs round 2 | AE vs pinned pick | RGB pixels and bounds vs pick |
| --- | --- | --- | --- | --- |
| `board-658-light` | `8.33987 (0.00015788)` | 61, x=139–150, y=9–20 | `6.59216 (0.000124795)` | 56, x=139–150, y=10–20 |
| `copy-revealed-658-light` | `8.39346 (0.000158895)` | 63, x=139–150, y=9–20 | `8.67582 (0.00016424)` | 63, x=139–150, y=9–20 |
| `board-1198-dark` | `8.65098 (0.000177565)` | 60, x=247–258, y=11–22 | `9.40523 (0.000193047)` | 66, x=247–258, y=11–22 |

Every differing pixel in both comparisons is inside the animated Building ring on atlas-1.3. The screenshots caught different frames of the ring. Main did not cause the pixel differences: the merge brought in gate-queue scripts, tickets, and docs, and the application source and Cargo inputs match the accepted head. The three new Before crops also match the pinned Before crops outside the ring. I fetched all six pinned images and verified that the local comparison files match the pinned `pr-assets` blobs byte for byte.

## Review notes

- Standards: No new findings. The Board and rendered test diff matches round 2, and `git diff --check` against the brief's base passed. `docket check --json` reported valid, no errors, and 28 warnings.
- Spec: No open findings. The new After crops match the approved placement. Only the Building ring's animation frame differs from the pick.
- Risk: This ticket changes no persistence, wire format, public API, shared configuration, or concurrency. Main's gate-queue change is limited to the gate scripts and never ran during capture. The app-source diff and the native runs verify that it did not change the pictured Board. The review did not requalify the inherited gate scheduler or rerun the rendered regression test; round 2 records the red/green test.

The gate was not run in this round, as directed. Publish runs it on the merged head. Nothing was pushed. Capture terminals `t78n` and `t78q` exited 0. No test sessions or child agents were started.

## Try it

Compare the [658 px hover Before](evidence/before-copy-revealed-658-light.png) with the [After](evidence/after-copy-revealed-658-light.png). On **Export the weekly report**, Copy moves from below the ID to beside the status marks. This is a native window: no devserve unit, URL, database, browser walkthrough, or video applies. No preview remains running.
