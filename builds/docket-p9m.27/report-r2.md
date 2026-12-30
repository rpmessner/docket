# Merge main into PR #657

Merged `origin/main` at `474c86be` into `feat/docket-p9m.27-gate-record`. Merge commit: `8146d8797f218de709b37f2ee0b8fecca35e0693`. The worktree is clean. Nothing was pushed.

`crates/docket-core/src/pull/merge_types.rs` now has one committed blob reader for `loop.md` and `gate-results.json`. No cached ref or missing path gives no record; lookup failures and non-regular entries remain errors. If the newest records ref has no `loop.md`, the reader can still find review history on an older ref. It stops on a read error. Both sides’ tests were kept.

## Verification

Ran with `nice -n 19` and `CARGO_BUILD_JOBS=3`:

- `cargo test -p docket-cli --no-default-features --locked --bin docket --test receipt --test help`: 146 passed. Includes the planning pull with no loop, malformed cached loops, cached review skips, and the new gate-record cases.
- `cargo test -p docket-core --locked --lib pull::`: 95 passed. `cargo test -p docket-core --locked --test carry --test carry_model --test merge_order`: 30 passed.
- `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo fmt --all --check`, and `git diff --cached --check`: passed. The initial fmt check flagged a line wrap; the rerun passed after that was fixed.
- `python3 -B -m unittest discover -s .agents/skills/verify-merge`: 4 passed. The `verify-merge.py` comparison against the local Claude hooks and Pi guard exited 0, with zero discrepancies across 441 file sets and 137 command checks.
- `docket check`: valid, zero errors, 22 ticket warnings.

No live GitHub merge was attempted.
