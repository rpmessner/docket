# docket-p9m.19.17 build report

## What changed

`docket-nwi.15` has three worktrees. Its Dec 22 loop record parses as `prepared` and names the clean `test/docket-nwi.15-verify-slots` checkout. Its last `resume` started Dec 20 at 06:52:32 UTC and freed its slot at 07:04:26 UTC. The other two worktrees, `wip/docket-nwi.15-slot-model` and `feat/docket-nwi.15-slot-proof`, also match the ticket. The old detector required exactly one checkout and an aggregate HEAD. The extra worktrees fail both conditions, so the reader kept replaying the `resume`. Neither the age of the preparation nor the intermittent missing PR roster caused the misranking.

`crates/docket-core/src/slots/collision/git.rs:207–266` now verifies the loop's matching path, branch, and readable HEAD before combining worktrees. The combined roster still supplies paths for collision checks and evidence for launch-failure checks. Only `crates/docket-cli/tests/slots.rs:819–890` also changed. `slots/reading.rs` is untouched; `docket-nwi.46`'s closest test insertion starts at base line 915.

After install, expect `docket-nwi.15` to rank as `new` and show `held_by`, not `unclaimed`, while blockers remain. The last read-only history sample at 04:00:34 UTC listed exact overlaps with `docket-nwi.34`, `docket-nwi.45`, and `docket-nwi.46` on `crates/docket-core/src/slots/reading.rs`. If the PR roster is unavailable, admission still waits for it. Once collision checks clear and a slot is free, expect a `new` grant. I did not launch the live ticket or run a capacity read against its journal.

## Evidence

The regression adds a clean replacement beside two saved worktrees after a freed `resume`. It first failed on the base with `granted: []`, `free: Some(2)` and `unclaimed: 1`, even with a healthy PR roster. After the fix the same read grants `new`, and `slot redeem … new` succeeds. The test also checks that the saved edit stays in the footprint and that prose-only intent remains unknown.

```sh
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 cargo test -p docket-cli --no-default-features --locked --test slots a_build_prepared_with_two_saved_worktrees_gets_a_new_grant
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 cargo test -p docket-cli --no-default-features --locked --test slots
```

All 90 slot CLI tests passed, including the p9m.19.16 replacement, mismatched-checkout, live fix-round and report-only resume checks, plus the existing redeemed-launch checks. `docket check` was valid with no errors and unrelated ticket warnings.

## Review notes

- **Standards:** No open findings. The change removes the second pass and keeps checkout verification in the Git read. The slot state machine, persistence format, and CLI fields did not change.
- **Spec:** No open findings. The regression proves that an earlier freed build can get a `new` grant despite sibling worktrees. The ticket's existing collision policy still applies.
- **Risk:** No open findings. A sibling cannot prove the preparation because the loop's path and branch must both match the same readable checkout. The existing mismatched-loop and live-round tests passed. The fixture verifies redemption; the live install and retry remain unverified.

## Commit and gates

Passing HEAD: `a9036d70a82a58d58452b9bfdc096041af1687f5`. The worktree is clean. The three-dot review base was `5889f43d33f72a11ad833d470eb1ac6b0df89290`. Closeout recorded the cached tracking tip `f5253bee96b7af87649e5cc374c44ee4f3b332cc` as its base and tested the passing HEAD above.

`closeout.py gate` recorded both commands in order in `builds/docket-p9m.19.17/gates.json`, each with exit 0:

```sh
env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 timeout 900 bash .agents/skills/verify-collisions/verify-collisions.sh
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh
```

```text
check_gate docket-p9m.19.17: ok
gates fix/docket-p9m.19.17-rebuild-resume: ok
```

No build work remains. Publication and any live retry stay with the coordinator. Finished command terminals: `t740`, `t742`. No interactive test sessions or scratch windows were opened.
