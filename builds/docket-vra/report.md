# docket-vra — partial: final gate blocked by the base

Commit: `e57a3164c6c707b53b578455112833c732f65b15` on `fix/docket-vra-symlink-path`, based on `29730edbf4c0191cd17c404208c147a63857b16d`. Worktree clean.

## What changed

`Repository::load` keeps the path spelling supplied by its caller. Git resolves the main checkout to its physical path. `Questions::list_for` compared those paths directly, missed the supplied snapshot, and tried to parse the tickets again. `crates/docket-core/src/question/store.rs` now keeps the exact-path fast path and compares canonical checkout paths on a mismatch. It still loads the main checkout separately when the paths refer to different directories or cannot be resolved. The regression in `crates/docket-core/tests/questions.rs` uses a symlinked parent and an invalid on-disk ticket to distinguish snapshot reuse from a fresh load. The original test is unchanged.

## Evidence

- **Red (`t68d`):** `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 cargo test -p docket-core --test questions --locked tests::question_list_uses_the_validated_ticket_snapshot_under_a_symlinked_parent -- --exact` failed before the fix. `Questions::list_for` returned `Parse` for `real/checkout/tickets/test-1.md`: `frontmatter`, `expected opening --- line`. This matches the Mac failure.
- **Green (`t68f` and post-commit):** `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 cargo test -p docket-core --test questions --locked` passed all 11 tests, also with `TMPDIR` set to a symlink on Linux. The unchanged `tests::question_list_uses_the_validated_ticket_snapshot` passed five consecutive exact runs with that `TMPDIR`.
- `docket check` in the main checkout reported `valid: true` with existing workspace warnings. `cargo fmt --all --check` and `git diff --check` passed.
- **Earlier `guard.rs:114`:** Same physical-vs-symlinked path shape, different bug. As recorded in `builds/docket-663/report-r3.md`, the guard test expected the alias spelling for a relative registry override, but the CLI correctly resolved it from the OS’s physical cwd. That fixture was already corrected. It does not use the question snapshot lookup. Both guard tests passed in this gate run.

## Review notes

- **Standards:** No findings. Path normalization is local to the comparison; no changes to loading contracts, lint policy, or existing assertions.
- **Spec:** No implementation findings. Linux reproduced the exact parse failure, then passed both snapshot tests. Native Mac verification is still open.
- **Risk:** No findings. The integration test proves alias identity matters: a fresh open still rejects the malformed ticket, while `list_for` returns the stored question. The comparison uses checkout directories, not the shared Git directory, so it does not conflate linked worktrees with the main checkout. No record formats, signatures, or writes changed. The workspace gate stopped before completing all suites.

## Final gate and remaining work

Ran the following from `~/dev/utils/docket` after the final commit:

```sh
timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-vra --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

`t68n` exited 1. `check_gate docket-vra: ok`, format passed (2 s), Clippy passed (43 s), then workspace tests stopped at `tests::host_protocol_stays_in_forge` (Cargo exit 101, `collision_model.rs:341`). This was the only reported failure and is the known base blocker assigned to `docket-p9m.19.9`. Per the brief, no attempt was made to fix it here. No passing full-gate receipt was recorded. Log: `~/dev/utils/docket/builds/docket-vra/gate-fail-1.log`.

Remaining: rerun the full Linux gate on a head containing the base fix. On work_mac, run `scripts/mac/check.sh --full` at the fixed head and repeat the original snapshot test five times. Terminals started: `t68d`, `t68f`, `t68n`; all exited. No child agent sessions or previews.
