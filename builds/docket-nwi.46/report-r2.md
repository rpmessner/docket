# docket-nwi.46: Merge round

Merged the cached `origin/main` tip at launch, `5889f43d33f72a11ad833d470eb1ac6b0df89290`. The clean build HEAD is `3ce2622aea81919d2e572f7cf31bee88f940614e`, with subject `chore(docket-nwi.46): merge main into fix/docket-nwi.46-stop-frees-slots`. Nothing was pushed.

## Conflict resolutions

- `crates/docket-cli/src/capacity.rs`: Kept main's collision wait mapping and `held_by` handling. Kept the separate `paused` field and excluded finishing grants from `next`; their grants remain visible in `granted`.
- `crates/docket-cli/tests/slots.rs`: Kept main's optional `place`, `ahead`, and `held_by` in the waiting-row fixture. Updated the two-resume assertions to use numbered places. Preserved the records fixtures using `files: Option<Vec<ForgeFile>>` and `ForgeFile { path, change_type }`.
- `crates/docket-core/src/slots/lifecycle.rs`: Kept `Stopped + BecomesStartable` for a first-build retry and `Paused + FinishingAsked` for a resume. `Paused` still refuses `BecomesStartable`. The matrix and diagram tests pass.
- `crates/docket-core/src/slots/reading.rs`: Kept main's attempt replay, claim retention, and retry rules. Applied owner-stop observations after attempt replay without dropping the collision claim. A verified new preparation treats an older `OwnerPaused` line as evidence of a previous build, so a replacement for a retired, paused build starts as `new`, not `resume`.

For docket-nwi.47: `docket capacity --json` adds optional `paused: string[]`. It contains sorted, machine-wide ticket IDs whose owner stop holds no slot. The key is omitted when the list is empty or capacity cannot rank. `slots_paused` keeps its separate meaning. The journal adds `event: "owner_paused"`. Stops use the existing `waits_on: instruction:<id>` hold link. No window presentation changed.

## Evidence

The merge-specific regression test `a_build_prepared_after_retiring_a_legacy_paused_build_ranks_as_new` failed with `resume` instead of `new` before the attempt-replay fix. It passed in the final focused run. The first-round red cases for slot release and requeue are recorded in `report.md`.

All Cargo commands used `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.

| Check | Result |
| --- | --- |
| `cargo test -p docket-cli --no-default-features --locked --test slots --test stalled` | 97 slots tests and 33 stalled tests passed |
| `cargo test -p docket-core --locked collision` | 15 matching tests passed |
| `cargo test -p docket-core --locked --test collision --test slot_lifecycle` | 5 collision and 3 lifecycle tests passed |
| `env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 timeout 900 bash .agents/skills/verify-collisions/verify-collisions.sh` | 14 passed. The widest search reached 414,018 states and 2,741,431 steps. |
| `docket check` | Valid, no errors. Existing claimed-without-terminal warnings remain. |

## Review notes

- **Standards:** Fixed the missing `NeedsAsk` refusal variant after the table merge. Extracted access and paused-ticket calculation to meet the function length lint without suppressions. No open code findings. The supplied-base diff picks up one whitespace warning in main's `builds/docket-p9m.19.15/report.md`; the diff against the merged main parent is clean.
- **Spec:** Fixed the replacement-build regression above. The CLI fixtures cover the next queued ticket getting the freed slot, two resumes sharing one slot in order, ordinary holds retaining existing behavior, and working or unknown terminals still counting. Main's collision waits, records pull handling, and first-build retries pass. Window presentation is out of scope.
- **Risk:** The CLI test `an_owner_stop_releases_capacity_but_not_unpublished_paths` shows the load-bearing distinction: `running` drops to zero and disjoint work gets the slot, while the overlapping ticket still waits. The exhaustive model checks its existing no-hold bounds; the CLI fixture checks the stop case. No real build was stopped, and mixed-version journal replay was not exercised. Older readers skip `owner_paused` and do not auto-requeue from it.

## Final gate

Ran once from `~/dev/utils/docket` in Herdr `t741`:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.46 --gate-timeout 3300 --gate 'env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 timeout 900 bash .agents/skills/verify-collisions/verify-collisions.sh' --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

```text
check_gate docket-nwi.46: ok
gates fix/docket-nwi.46-stop-frees-slots: ok
```

`gates.json` records both commands, in order, with exit 0 on `3ce2622aea81919d2e572f7cf31bee88f940614e`. The receipt's tracking base is `f5253bee96b7af87649e5cc374c44ee4f3b332cc` (#526), newer than the merged parent. The gate tested the build HEAD, not a further merge. Publication and any newer-tip check remain with the coordinator.

No interactive test sessions, previews, or windows were started. Command terminals `t73r`, `t73s`, `t73t`, `t73w`, `t73x`, and `t741` have exited.
