# docket-n0r.10: Merge main after #644

Captured: e4db49c32e656a9c566d746aa45fb5a66be7450e 9a478362f19f497ea20573a071310419faf73aa6

Merged `origin/main` into `feat/docket-n0r.10-move-projects` for PR #648. Both parents and the captured tree match the merge commit. The worktree is clean. Nothing was pushed.

## Conflict resolution

`crates/docket-cli/src/pull.rs` was the only conflict. The merge keeps #644's `facts_of` and `facts_with_changes` split, including the listing's pinned reads without refusal telemetry. The shared helper checks `followed_pull_facts` first. If followed facts are unreadable, it returns the error instead of falling back to type facts. Both review-skip callers use the existing unreadable-facts handling.

Move, compare, Return to type, History, and the Install row are unchanged. Neither side's tests were dropped.

## Verification

All Cargo checks ran with `nice -n 19` and `CARGO_BUILD_JOBS=3`. Tests used `RUST_TEST_THREADS=3`.

| Command | Result |
|---|---:|
| `cargo test -p docket-core --locked --lib settings` | 85 passed |
| `cargo test -p docket-core --locked --lib rules` | 32 passed |
| `cargo test -p docket-core --locked --lib pull::receipt::store` | 27 passed |
| `cargo test -p docket-core --locked --lib ticket_state` | 17 passed |
| `cargo test -p docket-cli --no-default-features --locked --test receipt --test settings` | 64 receipt, 11 settings passed |
| `cargo test -p docket-cli --no-default-features --locked --test ticket_state --test stalled` | 6 ticket state, 33 stalled passed |
| `cargo test -p docket-cli --no-default-features --locked --bin docket ticket_state` | 2 passed |
| `cargo test -p docket-window --locked --lib input_tests::projects` | 58 passed |
| `cargo test -p docket-window --locked --lib view::picker::settings` | 15 passed |
| `cargo test -p docket-window --locked --lib drawer::ticket_rules` | 1 passed |
| `cargo clippy --workspace --all-targets -- -D warnings` | Passed |
| `cargo fmt --all --check` | Passed |
| `docket check` | Passed with 19 ticket-state warnings and no errors |

The scratch Dispatch replay passed. The installed readers ignored a saved `never` before confirmation. After confirmation, Harbor Maps' Try it and Ferry Notes' Design followed `never` and then `always`. The window's **What will happen** agreed. The [replay log](evidence/dispatch-replay-r7/replay.log) is with the screenshots.

## Visual evidence

Recaptured all six pairs in private headless Sway and replaced the frames in `evidence/`. `manifest.json` is byte-for-byte unchanged. All twelve frames match round 6 pixel for pixel. Compared with the picked pictures, the after frames retain only the known right-header placeholder and **No install command** copy differences. The three after comparison bodies match the picked pictures pixel for pixel. The picked before frames use the older Install copy, and the picked before frame for **Difference found** lacks the saved Try it override used by the fixture. [Pixel counts](evidence/r7-pixels.log) cover every frame.

**Return to type** removed the follow marker. [History](evidence/r7-history-with-move-and-return.png) showed both the move and the return. No scratch windows remain.

The full publish gate and a real-project move were not run.
