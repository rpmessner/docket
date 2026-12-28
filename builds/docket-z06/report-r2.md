# docket-z06: Align v2 with main

Commit `9ab14d45b1ab61bae67c01600e6eddf1051169a2` is on `feat/docket-z06-script-contract`. The branch already contained cached `origin/main` at `b186180b`. The worktree is clean. I did not push.

## Cause and fix

The #632 merge added ticket-rule fields to `consumer_contract.json` but left `tests/fixtures/consumer-contract/2.json` unchanged. It also left two `repo rules.answer.stages[].why` keys. The JSON decoder kept the later entry, so the shipped inventory no longer matched the v2 snapshot.

Both v2 files now list:

- `repo rules` stage explanations with `risks` and `ticket_exception`, including their nested fields. The `why` key appears once.
- `ticket-rules show`, `set`, and `clear` with their positional forms, flags, and exception fields.
- `slot notice` with its grant ID argument, flags, response fields, and eight result values.
- `capacity report` with `--since`, `--until`, `--by-project`, and `--json`, plus report fields and the `grant_notices` rows and events from #649.

The patch changes only the shipped inventory and the v2 fixture. It does not change command behavior, refusal codes, v1, or the snapshot assertion.

## Verification

Before the fix, `cargo test -p docket-core --locked --lib changed_contract_requires_a_new_release_snapshot` failed at the release snapshot assertion with exit 101. After the fix, the same test passed in the contract set. I also checked that the files match byte for byte and contain no duplicate JSON keys.

All commands below passed under mise with `nice -n 19`, `CARGO_BUILD_JOBS=3`, and `RUST_TEST_THREADS=3`:

- `cargo test -p docket-core --locked --lib consumer_contract` (4 passed)
- `cargo test -p docket-core --locked --test 'slot*'` (59 passed)
- `cargo test -p docket-cli --no-default-features --locked` (635 passed, including the advertised command check, slot tests, and ticket-rule test)
- `cargo clippy --workspace --all-targets --locked -- -D warnings`
- `cargo fmt --all --check`

`docket check` returned `valid: true` with ticket and claim warnings. `git diff --check` passed. Logs are in `/tmp/z06-r2/`. I left the full gate for the coordinator's publish run.
