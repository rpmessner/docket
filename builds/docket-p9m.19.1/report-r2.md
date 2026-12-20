# docket-p9m.19.1 — Integration conflict resolution

**Passing HEAD:** `ecd68c8d2d394e6020de4c9e4b522351b4cc625c` against `174e2cda1b23a625041ba1b17da053eeee3c2d6c`. Merge commit: `622eac93`; `ecd68c8d` fixes the new test's enum import. See `report.md` for the original build and red/green evidence.

## Changed

- `crates/docket-core/src/doc/loop_record.rs`: retained the integration branch’s `current_stage` reader alongside the collision checkout and abandonment readers.
- `crates/docket-core/src/owner_ops/pull_listing.rs` and `crates/docket-window/src/pulls/forge.rs` and `crates/docket-window/src/pulls/forge/row.rs`: kept the shared `PullMetadata` and readiness checks from integration. The optional collision-only `isCrossRepository` flag travels separately through `OpenPull` to the window row. Missing or invalid flag data cannot reject a review row. No approval, rank, or visible behavior changed in this resolution.

## Evidence and review

- Focused CLI/core command: `cargo test --locked -p docket-cli -p docket-core --no-default-features --test slots --test slot_history --test collision --test forge_boundary` — 43 CLI slot, 17 core rank, 24 history, 4 collision, and 1 forge boundary tests passed in `t4mt`.
- `cargo test --locked -p docket-window --lib collision_origin_does_not_change_pull_readiness` — passed in `t4mz`. Its first run did not compile because the test lacked a `State` import; the corrected fixture covers missing, null, same-repo and cross-repo flags while readiness stays `Mergeable`.
- `git diff --check 174e2cda...HEAD` passed. `docket check` in the main checkout returned valid with no errors and existing ticket/work-branch warnings.
- **Standards:** Shared forge decoding remains in `owner_ops::pull_listing`; the resolution does not reintroduce a second window approval decoder. **Spec:** Both sides’ behavior retained; the unchanged-grants fixture passed. **Risk:** No new approval input or mutation; the window fixture proves the optional flag cannot change row readiness. No open Critical or Important findings. No live GitHub or visual check was run or needed for this merge resolution.

## Final gate

From `~/dev/utils/docket`:

```sh
timeout 6000 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.19.1 --gate-timeout 5400 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Recorded command list: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. `gates.json` records exit 0 at the passing HEAD. Terminal `t4n0` exited 0:

```text
check_gate docket-p9m.19.1: ok
gates feat/docket-p9m.19.1-collision-verdict: ok
```

No remaining build work; publication belongs to the coordinator. All focused and gate terminals exited. No interactive test sessions or scratch windows were started.
