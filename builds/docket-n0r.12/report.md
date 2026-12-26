## Summary
- `docket contract --json` now declares every field a `ready --go` row can emit in `launcher_fields["ready --go"]`, including `started_by`, which docket-n0r.4 added without declaring it.
- The list grew from 8 keys to 30: the ticket's own fields (`blocked_by`, `body`, `go`, `go_from`, …) and the optional row fields (`held_by`, `hold`, `pulls_checked`, `send_back`, `unreadable_hold`). Nothing was renamed or removed, so v1 snapshot compatibility holds.
- A new unit test serializes a `Ready` row with every optional field present and checks each key is declared. A new integration test runs `docket ready --go --json` in a settings-started scratch project, so `started_by` is really emitted, and checks it and every other key are declared.
- The existing presence check (`ready_json_keeps_the_fields_dispatch_reads`) now skips the keys that are only sometimes emitted. The new tests cover those.

## Evidence
- Red first: before the contract change, `ready_json_declares_every_field_it_can_emit` failed with `ready --go emits undeclared blocked_by`.
- After: `cargo test -p docket-cli --bin docket --test go_settings` passed (67 and 13 tests), as did `consumer_contract` in docket-core (2 tests).
- First gate failed on two clippy warnings in my tests (`items_after_statements`, `zero_sized_map_values`). I fixed both and committed.
- Final gate at HEAD `1ddf9be8eb5fb3ea745cf93ee513b64c8750fa0a`: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`, run through `closeout.py gate docket-n0r.12`, printed `gates fix/docket-n0r.12-contract-started-by: ok`.

## Merge Danger
Low. Only a JSON list gains entries, plus tests. A consumer that treats an unknown declared field as an error is the one thing to watch. The v1 snapshot test allows additions.

## Review notes
- Standards: `cargo fmt` and clippy pass. The new tests use `Option<IgnoredAny>` maps, because the repo disallows `serde_json::Value`.
- Spec: `started_by` is declared and every emitted top-level key is declared. I declared top-level keys only, not the nested keys of `hold`, `held_by` or `send_back`, because `launcher_fields["ready --go"]` is a flat list.
- Risk: the contract JSON is shared with the installer, so only additions were made. Siblings q9m.1 and q9m.2 edit other entries, so a textual merge conflict in `consumer_contract.json` is possible but small.
- Unverified: the gate passed at `1ddf9be8`, but I did not run the extra per-path `closeout.py gate` recording step from the brief beyond the gate above.
