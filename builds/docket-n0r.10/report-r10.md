# docket-n0r.10: Merge main after #647

Captured: 6d5667c93a915a6b199690b05c6a51af145fce8b 1ba1c5998c49e65f51244aa099abc3f9696282c9

Merged `origin/main` through #647 into the branch for PR #648. The worktree is clean. Nothing was pushed. The second parent was `origin/main` when the capture started. During the capture, `origin/main` advanced to `72ff588a` (#659). The evidence stays pinned to the commits above and does not cover #659.

`crates/docket-window/src/view/picker/settings/draw.rs` was the only conflict. The merge keeps the branch's Settings header layout and uses #647's boxed navigation for Back and History. `crates/docket-window/src/view/picker/settings/migration.rs` uses the same boxed style for the comparison's Back button. Compare and Confirm move use the raised primary style. Return to type uses the raised secondary style. The merge does not change move eligibility, settings writes, History entries, or the Install row's behavior.

## All 12 frames recaptured

The [capture](evidence/r10-capture.log) used private headless Sway, the same 1200×1010 light output, the same crops, and the same disposable Harbor Maps, Lantern Index, and Ferry Notes projects. The filenames and `manifest.json` are unchanged. The head binary came from an isolated Cargo target after a shared target reused the base binary. The tested source tree matches the merge commit's tree.

These are exact pixel counts against round 9, not differences between the before and after sides of a pair. The [pixel log](evidence/r10-pixels.log) confirms that the evidence in the main checkout matches the fresh PNGs. The [region log](evidence/r10-pixel-regions.log) locates every changed pixel band.

| Manifest frame | Before: changed pixels and location | After: changed pixels and location |
| --- | --- | --- |
| `not-moved-1600` | 184, **Change type** | 960, **Change type** (184) and **Compare before and after** (776) |
| `before-after-1600` | 184, **Change type** | 508, **Confirm move** |
| `difference-1600` | 184, **Change type** | 0 |
| `unreadable-type-1600` | 184, **Change type** | 508, **Confirm move** |
| `moved-return-1600` | 184, **Change type** | 204, **Return to type** |
| `moved-last-1600` | 184, **Change type** | 0 |

Every changed pixel comes from #647's restyle. The **Change type** and **Return to type** keys gained a thicker bottom edge. The blue **Compare before and after** and **Confirm move** keys gained a dark outline and a thicker bottom edge. The branch supplies Compare, Confirm, and Return, but none of the changes from round 9 come from new behavior, text, or layout on this branch. Back and History still match their old resting appearance.

The Sway replay confirmed that Compare leaves the type in use, a difference blocks confirmation, and Back leaves the project unmoved. Confirm moved only the selected project. Return removed its `follows` marker, and [History](evidence/r10-history-with-move-and-return.png) showed both entries. The Install row opened the no-command pane without changing the move. All capture processes exited. No scratch window remains.

## Checks

Cargo ran with `nice -n 19` and `CARGO_BUILD_JOBS=3`. Tests used `RUST_TEST_THREADS=3`.

| Command | Result |
| --- | --- |
| `cargo test -p docket-core --locked --lib settings` | 85 passed |
| `cargo test -p docket-cli --no-default-features --locked --test settings --test receipt` | 11 settings and 67 receipt tests passed |
| `cargo test -p docket-window --locked --lib view::picker::settings` | 15 passed |
| `cargo test -p docket-window --locked --lib input_tests::projects` | 58 passed |
| `cargo test -p docket-window --locked --lib input_tests::kit` | 16 passed |
| `cargo test -p docket-window --locked --lib drawer::ticket_rules` | 1 passed |
| `python3 -B -m unittest discover -s .agents/skills/verify-merge` | 4 passed |
| `.agents/skills/verify-merge/verify-merge.py` with the local hooks and Pi guard | [Exit 0](evidence/r10-verify-merge.log). All three guards switched. 441 file sets and 137 command checks, zero discrepancies. |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | Exit 0 |
| `cargo fmt --all --check`, `git diff --check`, and `docket check` | Exit 0. Docket reported no errors and existing ticket-state warnings. |

The full publish gate and a move of a real project were not run.
