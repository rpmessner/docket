# docket-oqc report: a wayfinder:map ticket gets pickup 'map'

Status: complete. Visual change: none, so no Design round, images or Try it.

## Summary

- A Go ticket labelled `wayfinder:map` now gets pickup `map` in `docket ready --go`. It sends no `[docket] ready` notice and is never counted as waiting for a slot.
- Its accounting in `docket stalled` is kind `map`, with its own ID as the `map`.
- Children keep `map`. Unlabelled Go tickets are unchanged. Other `wayfinder:*` labels are unchanged.
- Branch `fix/docket-oqc-map-pickup`, commit `50b1c7f3` (one commit on top of base `5cf1ebd3`).

## Changes

- `crates/docket-core/src/pickup.rs`: `wayfinder:map` added to `MAP_LABELS`. This one list drives pickup (`Pickup::at`), the ready-notice filter (`remote/notify.rs`), slot-wait exclusion, and stalled accounting.
- `crates/docket-core/src/stalled.rs`: `map_epic` returns the ticket's own ID when it carries `wayfinder:map`. Before, it only looked at ancestors, so a map ticket would have had no map.
- `crates/docket-cli/tests/pickup.rs`: new test `wayfinder_map_ticket_is_map_pickup_naming_itself`. It covers a map-labelled Go ticket, its `wayfinder:research` child, and an unlabelled Go ticket at `build-limit 0`.

## Evidence

- TDD: the new test failed before the fix (`left: "waiting_for_slot"`, `right: "map"`), then passed after it.
- `cargo test -p docket-cli --test pickup wayfinder_`: 3 passed.
- `cargo test -p docket-cli`: all suites pass.
- `cargo test -p docket-core --lib`: 147 passed.
- `cargo fmt --all --check`: clean.
- Final gate, run under the shared lock with `closeout.py gate docket-oqc`: `gates fix/docket-oqc-map-pickup: ok`. `builds/docket-oqc/gates.json` records exit 0 for `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` at tip `50b1c7f3ea8467450a1654ccd9b2ef2455fba296`.

## Review notes

Code review against `5cf1ebd3`, run in this session without subagents.

- Standards: the change is one label entry plus a 3-line early return. It follows the existing `map_work` and `map_epic` shape. No new abstraction. `cargo fmt` is clean. No findings.
- Spec: "A Go ticket labelled wayfinder:map gets pickup 'map' (no ready notice, never counted as waiting for a slot); its children keep 'map'; an unlabelled Go ticket is unchanged." Each clause has a CLI assertion. The no-notice clause is covered by the shared `map_work` check in `notify.rs`. No findings.
- Risk: no persistence or wire-format change. The `docket stalled --json` `map` field now reads the ticket's own ID for a map-labelled ticket. That is the decided behaviour. Concurrency: none. Public API: `MAP_LABELS` is private. No findings.

Unverified:
- The window wake test for the notice path (`wayfinder_go_sends_no_ready_wake` in `crates/docket-window/src/input_tests/wake.rs`) is gated behind `DOCKET_WAKE_TEST` and an isolated Herdr setup. I did not run it by hand. The notice fix is the same `map_work` check that the CLI test exercises. I added no new wake-level test.

## Remaining work

None in the build. Discovered work for the coordinator to file: none.

## Try it

Not applicable. No user-facing change; no preview unit started; no terminals started.

## Terminals

None started by this build. Nothing to kill.

## Commits

- `50b1c7f3` fix(docket-oqc): give a wayfinder:map ticket map pickup
