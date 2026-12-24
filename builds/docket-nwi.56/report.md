## Summary
`docket slot ask <ticket> <job>` on a ticket that already holds a live grant, or already waits, now says so with specifics instead of a bare "start it" followed by the usage hint.

- Granted: `<id> already has a slot granted for build after the pick. Start it by 2026-12-24T02:30:46Z.` (job and expiry as `Slot granted:` prints them).
- Waiting: `<id> already waits for a slot for build after the pick; place 1 in line.`
- Running or other refusals: unchanged.

Change is in `crates/docket-cli/src/capacity.rs` only (new `redundant_ask`, called from the `Slots::Refused` arm of `slot`). `crates/docket-cli/src/slots.rs` untouched. The refusal still exits 2 with the usage footer, as the existing test `an_asked_fix_round_goes_first...` expects, so the exit code is unchanged. A failed second read falls back to the old message.

## Evidence
- Two new tests in `crates/docket-cli/tests/slots.rs`: `asking_again_for_a_live_grant_names_its_job_and_expiry` and `asking_again_while_waiting_says_the_ask_is_queued`. Both failed before the fix (`already has a slot granted: start it.` / `already waits for a slot.`) and pass after.
- `cargo test -p docket-cli --test slots`: 109 passed.
- Final gate (`scripts/gate.sh` via closeout) passed at HEAD `3ad2d175bc6c6b9f440133e844d95d40b3ef24e1` (first run caught two clippy findings; fixed in the second commit).
- Gate command recorded: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`.
- Commits: d2d9947d, 3ad2d175.

## Merge Danger
Low. Message-only: grant rules, expiry and other exit codes unchanged. The refusal path now does one extra plain ranked read (`action: None`), which may log observations as any read does; it only runs on a redundant ask.

## Review notes
- Standards: clippy pedantic fixed (nested or-pattern, no `.ok()`, no wildcard enum match). No edits to the slot ranker or lifecycle.
- Spec: both "How to check" cases covered; times printed as `Slot granted:` prints them (full timestamp).
- Risk: no persistence or wire change. `--json` ask refusal still goes through the same error path.
- Unverified: the usage footer ("Try: docket slot ask --help") still follows the message, since all refusals use `usage()`; I left that alone to keep the exit-2 contract.
