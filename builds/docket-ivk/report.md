## Summary
- `publish_document` in `gate_carry.rs` now treats `builds/<ticket>/gates.json` as a non-document, the same as `loop.md`, `evidence` and `gate-fail-*.log`. closeout never copies it, so a "publish change documents" commit that holds one is no longer carried as a pure documents commit.
- One new test, `carried_gate_publish_documents_leave_out_the_gates_record` in `crates/docket-cli/tests/receipt.rs`. Only the filter changed.

## Evidence
- Red before the fix: the new test FAILED, other 3 `carried_gate` tests passed (`/var/tmp/ivk-red.log`).
- Green after the fix: `cargo test -p docket-cli --test receipt` gave 59 passed, 0 failed (`/var/tmp/ivk-green.log`).
- `cargo fmt --check` is clean.
- Commit: `b5c46623` on `fix/docket-ivk-gates-json`.

## Merge Danger
Low. One match arm and one comment in a refusal filter. It can only make the carry refuse more, never less, and only for a publish commit that holds a `gates.json`.

## Review notes
- Standards: matches the existing filter style; no new abstraction; comment updated.
- Spec: the ticket asks that change documents leave out `gates.json`. Done, with a red-first test.
- Risk: no persistence, wire format or API change. The refusal is fail-closed.
- **Gate recorded and passing at HEAD `b5c46623`** (third run, `t88m`, exit 0, "gates fix/docket-ivk-gates-json: ok"). Exact command:
  `(cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-ivk --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh')`
- Earlier failed runs, kept for the record:
  - Run 1 (`t87x`) failed in the unrelated `slots::window::tests::raising_the_limit_grants_the_waiting_ticket_on_the_next_poll`: "another docket process held the slot lock too long". This is contention with sibling gates, not this change. Log: `builds/docket-ivk/gate-fail-1.log`.
  - Run 2 (`t884`) timed out at the 1800s limit with no test failure, in the middle of the test run, after a 1452s slot wait. Machine load average was about 48. Log: `builds/docket-ivk/gate-fail-2.log`.
  - The slot-lock flake did not repeat in the third run.
- The `gate-fail-*.log` files sit in `builds/docket-ivk/` in the main checkout and are not committed.
- Test sessions started: none besides the gate terminals `t87x` and `t884`, both ended.
