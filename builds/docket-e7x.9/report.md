## Summary
- A machine that has never activated a managed build no longer reports the candidate's revision as the one it runs. Its check-in now carries `running_sha: null` (key kept, value null). With an active build it still reports that build's revision.
- The desktop accepts `running_sha` as null or absent (`Option<String>`, serde default) in the report, the stored machine entry and the machine view. Invalid or all-zero SHAs are still rejected.
- Reader text: an unknown running revision no longer reads as "Still on <target>".

## Evidence
- Before the fix both new tests failed: `updater_checks.CheckinFlow` (`running_sha` was the candidate's `8676f77…`, not None) and `test_checkins` (`invalid revision SHA` for None).
- After: `test_checkins` 6 OK; `cargo test -p docket-core --test checkins` (new `unknown_running_revision_is_accepted_and_never_reads_as_still_on_target`, also checks null and absent field parse), `-p docket-cli --test checkins`, `-p docket-cli --test updater` (runs `updater_checks.py`, incl. the new `test_checkin_before_any_activation_does_not_claim_the_candidate_as_running`) all pass.
- Final gate, once from the main checkout: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-e7x.9 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` → `gates fix/docket-e7x.9-running-sha: ok`, exit 0. Passing HEAD 3994784b.

### Wording changes (exact before → after, only when running revision is unknown)
- Failure detail (core, shown in the machine strip/CLI):
  - before (it was never unknown): `Update failed: build. Still on 8f3c2a1. Retrying.`
  - after, unknown: `Update failed: build. Running revision unknown. Retrying.`
  - Same swap for `Waiting for fork.`, `Waiting for hook update.`, `Incompatible updater.` (`Still on <sha>.` → `Running revision unknown.`). Known-revision text is unchanged.
- Window revision line (`crates/docket-window/src/checkins.rs`):
  - before: `Running <sha> -> Target <sha> · gen N` (running showed the target's own SHA, so it read `Running X · Target X`)
  - after, unknown: `Running unknown -> Target <sha> · gen N`

## Merge Danger
- Wire format: older desktops reject a null `running_sha` (their field is a required string) and would drop that check-in. This follows the brief's decision (nullable, not renamed); desktop and CLI should be updated together.
- Stored registry/snapshot JSON omits `running_sha` when unknown; older readers fail on that entry until updated.
- `scripts/updater_schedule.py`: one line touched (`running_sha = active.revision if active is not None else None`, in `_report_checkin`, ~line 516). No cargo-resolution lines touched (e7x.10).

## Review notes
- Standards: no new abstraction; Option fields mirror existing `error_code` handling. Fixed a clippy `let-underscore-drop` in my test.
- Spec: unknown, not the candidate's, when no active build; active build still reported; reader text no longer implies "on target". I chose null over the installed CLI's revision (it can't be known from there reliably).
- Risk (wire format): covered above; null, absent and invalid inputs are tested. Persisted registries written by older versions still parse.
- Unverified: window line wording was not visually captured (no window test for that line; gate compiles it). Windows UI change is two words, no layout change. Mac checks not run (work_mac).
- Commit: 3994784b `fix(docket-e7x.9): report no running revision before the first activation`.
