# docket-n0r.8: merge main after #632

Design: docket-n0r.8 docket-q-79b0f44f203d7cd1 7805e5dcd81ad532e415addbc079e1e732de059e6f88b356fd24bc96ee3cd7b3 A: build as drawn, but say 'No install command'.

Captured: b186180bfef4e12efb36c2333f20dc872e00e392 073b073707dba6d85e4b4db3690ffe435dd583b1

## Merge

`crates/docket-window/src/drawer.rs` was the only conflict. The ticket drawer renders #632’s **Ticket rules** card first and **Custom step results** below it. The rule preview still replaces the rest of the drawer body. The settings editor and Install replacement merged without manual changes. No tests from either side were removed.

Merge commit `073b0737` matches the tree used for the tests and head captures. The worktree is clean. Nothing was pushed.

## Checks

Cargo ran with `nice -n 19`, `CARGO_BUILD_JOBS=3`, and `RUST_TEST_THREADS=3`. Counts are per filter; some filters overlap.

| Command | Result |
| --- | --- |
| `cargo test --locked -p docket-core --lib` with `settings`, `rules`, `pull::merge_settings`, and `doc::custom_step_results` | 83, 31, 9, and 3 passed |
| `cargo test --locked -p docket-cli --no-default-features` with `--test settings` and `--test guard` | 11 and 2 passed |
| `cargo test --locked -p docket-window --lib` with `settings`, `drawer`, and `ticket_rules` | 36, 5, and 1 passed |
| `cargo clippy --locked --workspace --all-targets -- -D warnings` | Passed |
| `cargo fmt --all --check` and `git diff --cached --check` | Passed |
| `docket check` | Valid, with existing warnings |

Logs and the capture script are in `/var/tmp/docket-n0r.8-r3.GbtvOt/`. The full gate is left to publish. This round used fixture receipts and did not rerun the external Skills runner checks from [round 2](report-r2.md).

## Pictures

All five before/after pairs were recaptured in a private 1600×950 light Sway session with made-up data. The published crops use the existing [manifest](evidence/manifest.json). Both private sessions and all their windows exited.

| Capture | Difference from the picked A picture |
| --- | --- |
| `no-steps-1600` | The settings pane matches pixel for pixel. The adjacent Install summary says **No install command** instead of **Written in the project’s instructions**. |
| `add-step-1600` | The editor matches pixel for pixel. Only the adjacent Install summary differs. |
| `invalid-field-1600` | The editor, inline error, and disabled button match pixel for pixel. The Install summary differs, and the real saved fixture shows the existing coordinator/local-save message, partly outside the crop. |
| `step-results-1600` | **Ticket rules** is present on both the new base and head. It moves the results card 103px below its place in the mock. The separate cards keep rules and receipts distinct. With the results card aligned, the receipt rows match pixel for pixel; the heading omits the mock’s **Example data** label. |
| `install-words-1600` | The focused Install row matches A pixel for pixel. It also matches the new base. |
