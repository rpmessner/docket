# docket-n0r.10: Merge per-ticket approval rules

Captured: b186180bfef4e12efb36c2333f20dc872e00e392 0249d9a820dd0c1ade87c03cf0d4ce5c898ebed2

Merged #632 from `origin/main` into `feat/docket-n0r.10-move-projects`. The worktree is clean. Nothing was pushed. A final fetch confirmed `origin/main` had not moved; #650 was still open.

## Conflict resolution

- `crates/docket-cli/src/rules.rs`: `repo rules` reads the followed settings and build copy, then applies the ticket's exceptions. Projects still on types keep the factory answer.
- `crates/docket-core/src/pull/receipt/store.rs`: kept the moved document as the source for protected paths and pull facts, and passed the ticket's exceptions through to the merge answer. Unreadable exceptions do not grant an allowance.
- `crates/docket-core/src/settings/store.rs` and `crates/docket-window/src/view/picker/settings.rs`: kept the migration module, ticket rules store and picker copy. Move, comparison, Return to type, History, and the Install row remain. Neither side's tests were dropped.

## Verification

Ran with `nice -n 19`, `CARGO_BUILD_JOBS=3` and `RUST_TEST_THREADS=3`. All passed:

| Command | Result |
|---|---:|
| `cargo test -p docket-core --locked --lib settings` | 85 tests |
| `cargo test -p docket-core --locked --lib rules` | 32 tests |
| `cargo test -p docket-core --locked --lib pull::receipt::store` | 27 tests |
| `cargo test -p docket-cli --no-default-features --locked --test receipt --test settings` | 64 receipt, 11 settings |
| `cargo test -p docket-window --locked --lib input_tests::projects` | 58 tests |
| `cargo test -p docket-window --locked --lib view::picker::settings` | 15 tests |
| `cargo test -p docket-window --locked --lib drawer::ticket_rules` | 1 test |
| `cargo clippy --workspace --all-targets -- -D warnings` | Exit 0 after replacing `.ok()` with explicit error handling |
| `cargo fmt --all --check`; `docket check` | Exit 0; `docket check` reported no errors and 28 ticket-state warnings in main |

The scratch Dispatch replay exercised the installed readers against disposable projects. The type ignored a saved `never` before confirmation. After confirmation, Harbor Maps' Try it and Ferry Notes' Design followed `never` and then `always`. The window's **What will happen** agreed. Logs: `/var/tmp/docket-n0r.10-move-projects/r6-final-*.log`. Replay screens: `evidence/dispatch-replay-r6/`.

## Visual evidence

Recaptured all six pairs in private headless Sway and replaced them under `evidence/` without changing `manifest.json`. All twelve frames have zero changed pixels against r5. Compared with the picked pictures, the after frames retain only the known right-header placeholder and **No install command** copy differences. The picked before frames have the older Install copy; the picked before frame for **Difference found** also lacks the saved Try it override that the fixture now uses. The three after comparison bodies match the picked pictures pixel for pixel. The replay of Return to type removed the marker, and History showed both the move and the return (`evidence/r6-history-with-move-and-return.png`). No scratch window remains.

No full gate or real project move ran. The coordinator's publish gate and the real-project acceptance check are still outstanding.
