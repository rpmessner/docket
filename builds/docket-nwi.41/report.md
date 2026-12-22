# docket-nwi.41 — Partial: final gate blocked by the base

`docket stalled --json` now emits `slot_waits: [{"ticket": "…", "job": "fix_round"}]` for waiting jobs in the selected repo and scope. It omits the key when there are no waiting jobs. The CLI reuses the standings snapshot it already reads and serializes the existing `JobKind`. Human output, capacity ranking, and the skills repo are unchanged.

Changes: `crates/docket-cli/src/stalled.rs` and `crates/docket-cli/tests/slots.rs`. Commits: `747413cd4737b4238fa1f49a4621b1a902d714bd`, `3a89a101cc6066a6cbde17f5bcdf585a01003111` (HEAD).

## Evidence

- Red: `cargo test -p docket-cli --no-default-features --locked --test slots stalled_slot_waits` failed on the expected array: `left: Null`, `right: Array [Object {"job": String("fix_round"), "ticket": String("apple-zlh")}]` (`t67q`).
- Green: `cargo test -p docket-cli --no-default-features --locked --test slots --test stalled` passed 59 slot tests and 33 stalled tests (`t685`). The regression asserts the exact fix-round row, excludes the grant and running build, verifies that an empty queue omits `slot_waits`, and checks `stalled` does not recreate the capacity ranking lock.
- `python3 .pi/nwi41-read-probe.py target/debug/docket` in the build worktree observed `wait-history masks=[32, 16] (one open/close pair); no ranking lock` on the compiled CLI. The probe also seeded a foreign waiting ticket and confirmed it stayed out of the report.
- `cargo fmt --all --check`, warning-denied CLI Clippy, and `git diff --check` passed. `docket check` returned `valid: true`; it printed unrelated ticket warnings.

## Review notes

- **Standards:** Fixed the overlong command function, catch-all enum match, and untyped JSON in the test. Focused Clippy is clean. No open findings.
- **Spec:** The fix-round, occupied-slot, empty-queue and single-read checks passed. No open findings. Slot admission, lifecycle and ranking were outside this review because the diff does not touch them.
- **Risk:** The pinned unscoped JSON fixture still passes byte-for-byte when no jobs wait. The new field reuses `JobKind` rather than duplicating wire spellings. No open findings in Docket. Skills adoption was left for its own change and was not tested here.

## Consumer contract follow-up

Add these entries under `launcher_fields` in docket-nwi.35's contract:

```json
"stalled": ["slot_waits"],
"stalled.slot_waits[]": ["job", "ticket"]
```

`slot_waits` is optional and omitted when empty; `job` uses the existing slot job wire values.

## Final gate

From `~/dev/utils/docket`:

```sh
timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.41 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Terminal `t689` exited 1 at HEAD `3a89a101cc6066a6cbde17f5bcdf585a01003111`. Output: `check_gate docket-nwi.41: ok`; format and Clippy passed; workspace tests stopped on the brief's known `host_protocol_stays_in_forge` failure pointing to `collision_model.rs:341`. Full log: `builds/docket-nwi.41/gate-fail-1.log`. No passing full-gate HEAD yet. Rerun after the coordinator's merge round for docket-p9m.19.9. No base or protected files changed.

No previews, scratch windows, or interactive test sessions were started. Command terminals (`t67q`, `t67v`, `t67x`, `t680`, `t681`, `t684`, `t685`, `t689`) have exited.
