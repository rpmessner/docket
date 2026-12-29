## Summary

```diff
 launcher_fields (v1)
+  capacity.granted[]     → id
+  capacity.launching[]   → id
+  slot redeem.launch     → id
+  slot redeem --self     → id
```

The four slot outputs already print `id`. This change lists it in the launcher contract without changing CLI output. Per the coordinator’s scope decision, `stalled.skipped[]` stays out of the contract: it contains strings. Per-ticket `id` and `reason` live in `stalled.skipped_builds[]`.

## Evidence

- **Before:** The v1 contract omitted the four top-level IDs. A temporary test for `stalled.skipped[]` objects failed against real CLI output: `stalled.skipped[] has no object rows: [String("Pull request read skipped."), String("Terminals were not read.")]`. The test was dropped after the scope decision.
- **After:** `cargo test -p docket-cli --no-default-features --locked --test slots keep_the_fields_dispatch_reads` passed both CLI contract tests. `enforced_capacity_and_redeem_keep_the_fields_dispatch_reads` reads real output for all four entries. `cargo test -p docket-core --locked consumer_contract::tests` passed both v1 compatibility tests. Both runs used `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec --`.
- **Final gate:** From the main checkout, `timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.54 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` exited 0: `check_gate docket-nwi.54: ok`; `gates fix/docket-nwi.54-contract-ids: ok`. `builds/docket-nwi.54/gates.json` records the gate command with exit 0 at HEAD `a042cb1e0bc3a66b750e31d9a57aae9eee1bc8ba`. `docket check` also returned valid with no errors and unrelated claimed-ticket warnings.
- No interactive Try it: this changes the launcher contract only, not what the user sees.

## Merge Danger

**Door:** Two-way before release. Once downstream declarations rely on these fields, removing them would break the v1 contract.

**Blast Radius:** Launcher. The contract advertises four existing fields; slot behavior and CLI payloads are unchanged.

## Review notes

- **Standards:** No findings. Only `crates/docket-core/src/consumer_contract.json:31–41` changed; the four lists remain sorted. No lines in `crates/docket-cli/tests/slots.rs` or `stalled.rs` changed in the final diff.
- **Spec:** No findings against the coordinator’s revised scope. All four IDs are listed and checked; no stalled entry or output change landed.
- **Risk:** No findings. The existing CLI tests prove the fields are printed, and the v1 tests prove no released contract fields were removed. The downstream skills declaration was not tested or changed in this worktree. Whether skills needs `stalled.skipped_builds[].reason` remains a separate decision.
- Herdr command terminals `t7mn`, `t7mw`, and `t7n1` exited. No child agents or scratch windows were started.
