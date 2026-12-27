# docket-q9m.1 report: ask reuse

Branch `feat/docket-q9m.1-ask-reuse`, base `b5ff03021482e96b665b3a695fdb2765091e33ba`.
Commits: `b0c3c21c` (core), `ba0fe713` (CLI, contract, tests). Passing HEAD: `ba0fe7138185c16b519a83aba078572a57f19107`. Nothing pushed.

## What changed
- `docket-core/src/ask.rs` (new): `norm`, `decide`, `Outcome{Filed,Reused,Pull}`. Same kind and same trimmed fields reuse an open ask; a PR-URL hold means the PR is the ask; a new ask releases an owner hold.
- `Questions::file_or_reuse` and `Steps::file_or_reuse`: read, decide and write under the checkout write lock. New `with_write_lock_waiting` retries every 20ms for up to 20s, so a second concurrent filer sees the first record and reuses it.
- Reuse still runs question admission (research-review gate etc.). `--supersedes` never reuses.
- CLI: `question new` and `step create --ticket` use it. `step create` with `--copy` or `--run` needs `--machine` (message matches ask.py). JSON for a reused ask is the record plus `"reused": true`. The field is omitted when false, so existing output is unchanged. A reuse prints a note on stderr.
- Contract: `consumer_contract.json` `launcher_fields` now has `question new: [reused]` and `step create: [id, reused]`.
- No opt-out flag was added.

## Tests
- `crates/docket-cli/tests/steps.rs`: `the_same_step_ask_is_reused_and_a_different_one_files_a_new_one`, `the_same_question_is_reused_by_kind_title_and_ask`, `two_processes_filing_the_same_ask_make_one_record`, `a_new_ask_replaces_the_owner_hold`, `a_step_filed_over_an_owner_hold_replaces_it`, `copy_and_run_steps_need_a_named_machine`.
- `crates/docket-cli/tests/contract.rs`: `contract_lists_the_ask_filing_verbs_and_the_reused_field`.
- `crates/docket-cli/tests/tests/design.rs`: `successor_blocks_previous_pick_even_after_withdrawal` now documents that an identical design ask is reused.
- Unit tests in `ask.rs` cover matching and `a_different_open_ask_files_a_new_one`.

## Not matched from ask.py
- ask.py refuses a different open ask with "already has open ... withdraw it". Docket files a new one, as the brief says and as existing callers need.
- The `docket stalled` check for in_review PRs is not matched.
- `step create` without `--ticket` does not reuse (there is no ticket to match against).

## Evidence
- `cargo clippy --workspace --all-targets`: zero warnings.
- `cargo test -p docket-core -p docket-cli --no-fail-fast`: all pass (exit 0).
- Final gate, `closeout.py gate docket-q9m.1 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`: "gates feat/docket-q9m.1-ask-reuse: ok" at HEAD `ba0fe713`. It waited 3724s for a slot. Gate command list: that one command.
- Test terminal: `t88v` (gate, exited 0).

## Review (in-session, vs base)
- Standards: no findings. Clippy-driven fixes were applied (arithmetic, typed JSON, no lossy UTF-8, field naming).
- Spec: all required behaviours are tested. No open findings.
- Risk, wire format: `reused` is additive and only appears when true. Contract fixture is unchanged.
- Risk, concurrency: read, decide and write are in one lock. A 20s wait that times out returns the lock error. `create_with_details` now takes the write lock too, which was fail-fast before.
- Fixed during review: reused asks bypassing the review gate; the supersedes ask being reused; a hard-coded host string, now `forge::pull_identity`.
- Open: none.

## Remaining
- sk-ax0.1 switches skills over to call this; ask.py stays as is.
