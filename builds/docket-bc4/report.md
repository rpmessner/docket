# Report: docket-bc4 — loop records: parse stage-log lines into `stage_log`

## Summary
`docket doc show loop <ticket> --json` now returns each `- Stage log: {json}` line as a typed entry in a `stage_log` array, in file order, instead of under `unknown`. A malformed stage-log line stays visible under `unknown` with its line number and text; it does not fail the record.

Branch `feat/docket-bc4-stage-log` (worktree `~/dev/utils/stagelog`), not pushed.

Commits:
- `0a1a8629` feat(docket-bc4): parse loop stage-log lines into stage_log
- `5dd51ef8` test(docket-bc4): cover stage_log in doc show loop
- `e2aaa482` merge of `origin/feat/docket-dnc.37.3-split-desk` (aac3ae3a, PRs 378/379), per coordinator instruction, before the final gate

## What changed
- `crates/docket-core/src/doc/loop_record.rs`
  - `StageEntry` (typed): `at`, `kind` required; `from`, `to`, `graph`, `reason`, `evidence`, `foreman` optional; `raw` holds the line's JSON as written, so unknown keys are kept, not rejected.
  - `at` must parse as a timestamp.
  - `parse` handles `- Stage log:` lines before `consume`, so they never reach `unknown` when valid. Malformed ones go to `unknown` with `line` and `text`.
- `crates/docket-core/src/doc/loop_record/tests.rs`: two unit tests (typed entries in file order with a stage line, a stage line, and an event line; malformed lines kept under `unknown` with their line number).
- `crates/docket-cli/tests/documents.rs`: CLI test that `doc show loop --json` returns `stage_log` and reports the bad line.

## Evidence
- Unit tests: `cargo test -p docket-core --lib loop_record` → 10 passed.
- CLI test: `cargo test -p docket-cli --test documents loop` → 2 passed.
- `cargo fmt --all --check` clean; clippy with `CARGO_BUILD_WARNINGS=deny` clean for `docket-core` and `docket-cli`.
- Final gate (`closeout.py gate docket-bc4 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`) at `e2aaa482`: ok.
- Per-command gates at `e2aaa482` (one `--gate` each, in order):
  1. `command /usr/sbin/mise exec -- cargo fmt --all --check`
  2. `CARGO_BUILD_WARNINGS=deny command /usr/sbin/mise exec -- cargo clippy --workspace --all-targets --all-features --locked`
  3. `INSTA_UPDATE=no timeout 600 /usr/sbin/mise exec -- cargo test --workspace --locked`
  4. `command /usr/sbin/mise exec -- cargo deny --locked check`
  5. `python3 scripts/lint_floor.py guard/lints.floor.toml Cargo.toml`
  6. `scripts/guard-text.sh`
  7. `python3 -m unittest discover -s scripts -p 'test_*.py'`
  Result: ok.
- Gate failure before the merge: the first per-command run failed with exit 127 because I wrote `timeout 600 command ...`; `command` is a shell builtin and can't follow `timeout`. Fixed to `timeout 600 /usr/sbin/mise ...`. Its log is at `builds/docket-bc4/gate-fail-1.log` (main checkout). No code problem.

## Review notes
Standards:
- Follows the loop parser's existing pattern (typed struct, `serde`, `jiff` for time, `line N:` errors).
- Clippy's disallowed-types rule forbids `serde_json::Value`/`Map`, so the unknown keys are kept as `raw` text instead of a map. Fixed.
- `consume` was over the 100-line limit; the stage-log branch moved into `parse`. Fixed.

Spec:
- Each stage-log line → typed entry, file order, not under `unknown`: verified by unit and CLI tests.
- Malformed line reported with its line number: verified (`unknown[].line`).

Risk:
- Persistence/wire format: additive `stage_log` key on the JSON output; no existing key changes.
- Fail-closed was rejected on purpose: `herdr.rs` (`self_build_coordinator`, `read_loop_in` callers) and `coordinator/notices.rs` treat a read error as "no build". A single bad stage line would have silently broken coordinator routing for that build. The malformed line stays under `unknown` instead. Coordinator should confirm this choice; the strict alternative (fail the record with `line N:`) is a one-line change.
- Journal records (`# Loop: swarm …`, factory blueprint pilot) now also parse stage-log lines. Previously they were `unknown`. Other line types in journals are still untouched.

Open / for the coordinator:
- The brief's typed field list has no `event` or `stage`. Event lines (`kind: "event"`) carry those keys, so they are only readable through `raw` today. I did not add them, because the schema was given as a list. Say if you want them typed.
- No `unknown` consumers exist today (brief), so no caller sees fewer entries.

Unverified / not done:
- Browser and walkthrough checks: none. No user-visible change (`Visual change: No`), no registered app involved.
- Not exercised: a live skills-factory loop record. Test data is the producer's shape from `skills/3yv-takeover/skills/dispatch/scripts/test_launch.py`.

## Try it
Not user-facing. CLI check:
- `docket doc show loop <ticket> --json` against a loop with a `- Stage log:` line now shows `stage_log`; a bad line shows under `unknown` with its line number.

## Remaining work
None for the brief's scope, except the coordinator decisions above.

## Test sessions
None started. No `hc` terminals were created by this build.
