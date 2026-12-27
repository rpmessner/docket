# docket-q9m.2 report: ordinary and stop instructions

Branch `feat/docket-q9m.2-instructions`, base `b5ff0302`, passing HEAD `541b48db`.

## What changed
- `docket-core/src/instruction.rs` (new): reads the `[instruction ID ...]` ticket notes that instruct.py writes. It covers the created, stop (`stop round N terminal tX`) and outcome (`seen|acting|paused|done`) forms. Kinds are ordinary, stop (has a terminal) and resume (text `resume <ticket>`). It provides `binding_stops`, `rows`, `pending`, `check_submission`, `record` and `outcome`.
- The outcome lifecycle is a `docket_fsm::machine!` table. It matches instruct.py's refusals: `illegal transition X -> Y`, paused needs `lookup ` evidence, `use stop for a stop instruction`, `not a stop`, `empty text or evidence`, and done+done as a no-op.
- A completed non-stop done releases the `instruction:<stop id>` hold once.
- `Repository::note_checked` does the read, validate and append under the repo write lock. `holds::waits_on` supports the release.
- CLI: `instruction new|outcome|stop|resume|status|pending|check`. `instruction outcome` with one word still goes to abandon, unchanged. `--evidence` is no longer swallowed as step evidence for `instruction` commands. The catalog and help are updated.
- Contract: `docket contract --json` has an additive v1 `commands` map. It lists each instruction verb with its flags. `matches_release` treats it additively, and fixture `1.json` is unchanged. Entries are kept separate from q9m.1.
- Existing notes are never rewritten. instruct.py is unchanged.

## Tests
- core `tests/instruction.rs` (11) and `consumer_contract::v1_lists_the_instruction_verbs`.
- cli `tests/instruction_lifecycle.rs` (6):
  - an_ordinary_instruction_runs_to_done_and_leaves_pending
  - refusals_name_the_rule_and_exit_nonzero
  - a_stop_and_its_resume_run_through_the_cli
  - check_refuses_a_submission_while_a_stop_binds
  - notes_written_by_instruct_py_read_back
  - the_contract_lists_the_instruction_verbs
- The abandon tests in `tests/instruction.rs` pass unchanged.
- Parity check on a scratch repo: `docket instruction status/pending --json` matched `instruct.py status/pending --json` in content (ids, kinds, statuses, order, binding).

## Gaps versus instruct.py
- Herdr effects stay in skills: `hc interrupt`, the `terminal()` lookup, and creating the stop's `docket hold`. Docket only releases that hold on a completed resume.
- Refusals print as `<root>: <reason>`, not bare text.
- instruct.py's checkout lock is replaced by the repo write lock.

## Commits
10c0431f model, d2505e40 contract, ff41e25d CLI, 96e4b26f test fix, 0e518f08 catalog routes and examples, 541b48db root help fixture.

## Gate
Command: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`, run through `closeout.py gate docket-q9m.2`. Result: ok at HEAD `541b48db`.
- Run 1 failed on two catalog tests (routes and examples). Fixed in `0e518f08`.
- Run 2 failed on `new_hold_releases_its_grant_on_the_next_poll` with "another docket process held the slot lock too long". That is contention on the machine-wide slot lock. The test passes alone.
- Run 3 failed on the root help fixture. Fixed in `541b48db` after a full local `cargo test --workspace` passed.
- Run 4 passed.

## Review (in-session)
- Standards: no findings. clippy `-D warnings` is clean and fmt is clean. No new abstractions.
- Spec: no findings. The stop-freeing rule (any later non-stop done) and check being stop-only follow instruct.py. My first CLI test assumed otherwise, so I fixed the test.
- Risk, record format and replay: no Critical or Important findings.
  - Parsing is strict on the note shape, so unrelated notes are ignored.
  - Duplicate ids and orphan outcomes refuse, as in instruct.py.
  - Every write reads back its own note.
  - Minor: `release_resumed` repeats on a repeated done. This is idempotent.
