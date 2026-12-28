# docket-n0r.10: Merge main after #659

Captured: 72ff588a33fbae31601c845fc8a17b8eaa54ab26 60b1de05f94c6935cfc15c6ef051f19eaaefb093

Merged #659 into the branch for PR #648 without conflicts. The merge did not change the Settings source files. The worktree is clean. Nothing was pushed. `origin/main` has since advanced to `94b96d18` (#639), which changes only a research note and a ticket. The capture uses the requested base, which is the merge's second parent.

## Screenshots

Recaptured all six pairs in private headless Sway with the same 1200×1010 light output, crops, and disposable projects as round 10. The binaries came from separate Cargo targets. The [pixel log](evidence/r11-pixels.log) shows **zero changed pixels across all 12 frames**. The PNGs in the main checkout match the fresh captures, and the filenames and `manifest.json` are unchanged.

The [capture replay](evidence/r11-capture.log) checked the blocked comparison, confirmation, Return to type, [History](evidence/r11-history-with-move-and-return.png), and the no-command Install pane. All capture processes exited. No scratch window remains.

## Checks

Cargo ran with `nice -n 19` and `CARGO_BUILD_JOBS=3`. Tests used `RUST_TEST_THREADS=3`.

| Command | Result |
| --- | --- |
| `cargo test -p docket-core --locked --lib settings` | 85 passed |
| `cargo test -p docket-core --locked --lib pause` | 3 passed |
| `cargo test -p docket-cli --no-default-features --locked --test settings --test receipt --test pause --test slots` | 11 settings, 67 receipt, 4 pause, and 127 slots tests passed |
| `cargo test -p docket-window --locked --lib view::picker::settings` | 15 passed |
| `cargo test -p docket-window --locked --lib input_tests::projects` | 58 passed |
| `cargo test -p docket-window --locked --lib input_tests::kit` | 16 passed |
| `cargo test -p docket-window --locked --lib drawer::ticket_rules` | 1 passed |
| `cargo test -p docket-window --locked --lib pause` | 3 passed |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | Passed |
| `cargo fmt --all --check`, `git diff --check`, and `docket check` | Passed. Docket reported no errors and ticket-state and notice warnings. |

The full publish gate and a move of a real project were not run.
