## Changed

Commit `2efa72828a76411028ecc1288cda4533bf172933` on `feat/docket-583-connect-refusal`.

Foreman can refuse a frame by ID or by its 1-based stdout line number. A refused offer fails and releases its slot if it is still offered. Refusing a duplicate start does not stop a claimed run. A refused answer leaves the run waiting and retries once per new connection until acknowledged. A refused Stop is not replayed; the slot stays held until `finish`. A refused hello ends the session without changing open runs. `docket show <ticket> --json` exposes the refusal in `foreman.refusal`. The run table and retry rules are in `docs/specs/foreman.md`.

## Schema handoff to Foreman (t807)

Regenerated `crates/docket-cli/tests/fixtures/connect.schema.json` with `docket connect --schema`. The root version constant changed from `1` to `2`, and hello now advertises and requires v2. The only new variant is `FromForeman` `type: "refusal"`, with optional nullable `id` (string), optional nullable `line` (uint32), and required `reason`. The new `DeliveryRefusalReason` enum contains `unparseable`, `schema`, and `unsupported_version`. `FromDocket`, including its existing refusal codes, is unchanged. Foreman must update its pin before talking to this version.

## Verified / how to try

- `cargo test -p docket-cli --no-default-features --locked --bin docket --test connect`: 65 unit and 17 connection tests passed. The scratch CLI tests reproduce refusal, reconnect and slot behavior without touching the live queue. Before the fix, the declined offer reappeared in hello and the answer/hello refusals were rejected as unknown frames.
- `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, and `docket check` passed. `docket check` reported existing ticket-state warnings.
- Slot checks: 124 CLI slot tests, 60 core slot integration tests, plus five exhaustive capacity searches and four CLI lock tests via `verify-slots.sh` passed.
- `target/debug/docket connect --schema` byte-matches the fixture. A structural comparison against v1 confirmed no schema changes beyond those listed above.

Live interoperability with Foreman and the full merge gate were not run in this build session.
