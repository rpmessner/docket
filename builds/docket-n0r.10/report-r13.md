# docket-n0r.10: Merge settings sync and recapture

Captured: 20981c3628badd49137d93188130ec69636087cf 60e7aa4f56c7b17060affb4149fda5df615b2d1c

Merged settings sync (#633) into PR #648 in `88bb87b1`. Main advanced to gate records (#657) during verification, so `60e7aa4f` merges that tip without conflicts. The capture base is the second parent of `60e7aa4f`. The build worktree is clean. Nothing was pushed.

## A move changes only the machine where you confirm it

- **Move** and **Return to type** stay local. So do the legacy type, the `follows` marker, the last-move latch, the running-build copies, and the protected folders copied from that machine's type. No other machine switches rules or loses its own Return option. Neither action requires a network connection.
- Shared project settings still sync, including the saved template, custom steps, and Install. They take effect only where the project follows settings. An unmoved or returned checkout receives the saved settings without enforcing them. Compare blocks a move if an existing shared template differs from the local type rather than replacing the shared template. Machine exceptions and ticket exceptions stay local.
- Move and Return keep the sync history and any unanswered disagreements. Followed pull decisions still fetch once before allowing a merge without Approve, use the last validated copy when offline, and apply the stricter of the current settings and the build copy.

The two-machine test first found [protected folders crossing machines](evidence/r13-protected-folders-red.log) and [Compare losing a shared template](evidence/r13-shared-template-red.log). It now verifies the local source switches, shared edits and template, and blocked comparison. The [sync window replay](evidence/r13-sync-window.log) showed both disagreements beside History. Choosing an Approve value saved that choice and left the Review disagreement open.

## All 12 frames compared with round 12

The [private headless Sway replay](evidence/r13-capture.log) used the same 1200×1010 light output, made-up projects, and crops. It checked blocked comparison, Back and Compare again, confirmation, Return to type, [both entries in History](evidence/r13-history-with-move-and-return.png), and the Install pane with no command. All capture windows closed.

| Manifest entry | Before: changed pixels | After: changed pixels |
| --- | ---: | ---: |
| `not-moved-1600` | 282,082 | 303,832 |
| `before-after-1600` | 213,660 | 0 |
| `difference-1600` | 216,073 | 0 |
| `unreadable-type-1600` | 213,660 | 0 |
| `moved-return-1600` | 282,082 | 292,161 |
| `moved-last-1600` | 282,082 | 281,711 |

**#647 contributes no new differences.** Both round 12 commits already include its control restyle. #657 also contributes no visual changes. The new differences are from #633's sync UI, plus its placement next to the move controls on this branch:

- **All six before frames:** An amber **Saved here only** badge appears next to History and shifts the coordinator label left. In `before-difference-1600` the badge replaces the longer saved-on-this-machine sentence. The amber setup banner shows **Settings stay on this machine**, explains why, and adds **Set up the repository**. The steps and both right-side panels move down 68 px. In the tall crops, Releases reaches the bottom and its summary and the footer are outside the crop. In the short crops, the Approve summary is cut off, the After the merge heading and Install move out of frame, and only the start of the visual example fits below the bug example. The dependency example moves out of frame.
- **After, not moved:** The same banner goes above **Not moved**. The status row, Compare button, steps, and examples move down 68 px. The crop now ends at **Not yet here**, above Checks and Releases.
- **After, moved with Return:** The banner goes above **Uses settings** and moves that row, the steps, and the examples down 68 px. **Return to type** stays in place. The crop now reaches the start of Checks but not Releases.
- **After, last move:** The banner sits directly above the steps and examples and shifts them down 68 px. The Releases label still fits, its summary is cut off, and the footer is out of frame. In both moved frames the bold sync badge replaces the old `· Saved here` suffix. In all three after overviews the Runner label shifts left to make room for the badge.
- **After, comparison, difference, and unreadable type:** All three comparison views are pixel-identical to round 12. No badge or sync banner was added inside Compare.

The [pixel counts](evidence/r13-pixels.log) and [changed regions](evidence/r13-pixel-regions.log) cover every named frame. The main checkout's PNGs match the new captures byte for byte. `manifest.json` and all 12 filenames are unchanged.

## Checks

Cargo ran with `nice -n 19` and `CARGO_BUILD_JOBS=3`. Tests used `RUST_TEST_THREADS=3`.

| Command | Result |
| --- | --- |
| `cargo test -p docket-core --locked --lib`, filters `settings`, `rules`, and `pull::receipt::store` | 108, 33, and 28 passed |
| `cargo test -p docket-cli --no-default-features --locked --test settings --test receipt --test guard` | 11 settings, 75 receipt, and 2 guard tests passed |
| `cargo test -p docket-window --locked --lib`, filters `view::picker::settings`, `input_tests::projects`, and `drawer` | 16, 61, and 5 passed |
| `python3 -B -m unittest discover -s .agents/skills/verify-merge` | 4 passed |
| `verify-merge.py` with the local Claude hooks and Pi guard | [Exit 0](evidence/r13-verify-merge.log) on `60e7aa4f`. All three guards switched. 441 file sets and 137 command checks, zero discrepancies. |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | Passed |
| `cargo fmt --all --check`, `git diff --check`, and `docket check` | Passed. Docket reported existing ticket-state warnings and no errors. |

`docket check --all` passed in the build worktree. In the main checkout it flagged seven unrelated untracked documents outside the layout; it did not flag this report.

I did not run the full publish gate or change a real project's rule source.
