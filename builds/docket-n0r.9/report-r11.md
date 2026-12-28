# docket-n0r.9: merge custom steps and recapture Settings

Captured: 4ee327ac638bc29f68adbd0415397e5e2b64c796 0d177b842feeed05393d0b92dd9359229395f83b

Merged `origin/main` into PR #633. The conflict in `crates/docket-window/src/view/picker/settings.rs` now keeps both #654's custom steps and this branch's sync badges, banners, and actions. The merge also adds the replacement install command to the sync field list. Without that change, a concurrent review-setting edit on another machine could drop the install command. The regression test reproduced the loss and now passes. The worktree is clean. Nothing was pushed.

## What changed in the pictures

I recaptured all 11 [manifest images](evidence/manifest.json) in private headless Sway, using the same `music-app`, `studio`, and `laptop` fixtures. The light captures are 1600×640 and the dark captures are 800×640. The PNG names and manifest are unchanged.

All visible differences from [round 10](report-r10.md) come from #654. Its **Before the pull request** row, with **No custom steps**, goes between **Try it** and **Approve**. Where the old image showed **Approve**, the new row takes its place. **Approve** moves down with its selected highlight, summary, changed badge, and chevron. In the unbannered wide views, the moved row still fits but pushes **After the merge** and the top of **Install** below the fold. In the two wide views with single-message banners, **Approve** itself now falls below the fold in the list; its detail pane stays visible. The new after-merge **Custom steps** row is below the fold in every listed capture.

| Capture | Base vs. previous base | Head vs. previous head |
| --- | --- | --- |
| `synced-1600` | New row; Approve moves down; After the merge and Install leave view. 26,358 pixels. | Same change. 26,358 pixels. |
| `here-only-1600` | Same as unbannered synced base. 26,358 pixels. | New row replaces visible Approve in the list. 10,960 pixels. |
| `disagree-1600` | Same as unbannered synced base. 26,358 pixels. | Pixel-identical. The disagreement banner keeps the changed rows below the fold. |
| `sync-failed-1600` | No base image. | New row replaces visible Approve in the list. 10,960 pixels. |
| `here-only-800` | Pixel-identical. | Pixel-identical. |
| `disagree-800` | Pixel-identical. | Pixel-identical. |

The narrow captures show the detail pane, not the step list. Nothing changed in the rail, footer, detail pane, badges, banners, or actions. The #647 restyle was already in round 10. The sync indicators and actions still distinguish this branch from main, but did not change in this recapture.

In the captured window, **Set up the repository** opened the private-repository instructions, **History** opened with both disagreements still pending, **Keep studio's** resolved Approve and left Review pending, and **Try again** sent the offline save to `laptop`. No scratch windows remain.

## Checks

All Cargo commands ran with `nice -n 19` and `CARGO_BUILD_JOBS=3`.

| Command | Result |
| --- | --- |
| `cargo test -p docket-core --lib --locked settings` | 98 passed, including the install sync regression |
| `cargo test -p docket-cli --no-default-features --locked --test settings --test contract --test guard` | 22 passed |
| `cargo test -p docket-window --lib --locked` | 1,268 passed on the initial merge resolution |
| `cargo test -p docket-window --lib --locked input_tests::projects::settings` | 18 passed after the install sync fix, including custom steps and repository setup |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | Passed |
| `cargo fmt --all --check` and `git diff --check` | Passed |
| `docket check` | Valid in both checkouts; existing ticket-state warnings |

The full repository gate was not run. Check logs, prior PNGs, and comparison plates are in `/var/tmp/docket-n0r9-r11.t4bLhb/`.
