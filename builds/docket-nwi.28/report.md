# docket-nwi.28: P0 slot ranking and specified designs

## What changed

- P0 goes first in the shared queue, ahead of finishing work and jobs from higher-ranked projects. P0 also wins when a project chooses a job for its own guaranteed slot. The old order still applies within the P0 group and within the non-P0 group.
- Another project can still reclaim its guaranteed slot before a P0 job gets shared or lent capacity. Holds, caps, slot totals, and existing running builds are unchanged.
- An approved ticket with `Visual change: Specified` and a leftover `design` label queues as `new`. An old design-round wait or unused grant leaves and rejoins as `new` on the next read. An open or set-aside pick still blocks pickup. Evidence that the design round started takes precedence over reclassification.

## Evidence

- Rank RED (`t4w3`): `cargo test -p docket-core --locked --test slots urgent_new_work_takes_the_next_free_shared_slot` granted `s2` (a non-P0 fix round) instead of `f1` (P0 new work). GREEN: the full queue grants nothing, then `f1` wins the first shared opening. The reclaim fixture grants skills its own slot first and gives the next opening to the P0. The order comparison removes the added P0 from the results and compares the remaining grants to the unchanged control, then compares the same order with every control job set to P0.
- Design RED (`t4w7`, `t4wf`): `cargo test -p docket-cli --no-default-features --locked --test slots` with `an_approved_specified_ticket_with_a_design_label_grants_new_work` and `an_unstarted_design_round_rejoins_as_new_when_specified` respectively returned `design_round` instead of `new`. GREEN: real CLI reads in temporary repositories grant `new` for fresh entries, old waits, and unused grants. A worker seen starting during the edit is still counted as a `design_round`. A separate design test preserves open and set-aside picks.
- Preflight `t4wq` exited 0: `cargo fmt --all --check`; deny-warnings `cargo clippy -p docket-core -p docket-cli --all-targets --no-default-features --locked`; and `cargo test -p docket-core -p docket-cli --no-default-features --locked --lib --test slots --test slots_replay --test slot_history --test stalled --test write`. The historical replay pins three additional grant-time changes due to P0 and no other new differences.
- `git diff --check 40833877aa09603d4933ec455ff2bb578aa23583...HEAD` passed. `docket check --json` in the main checkout returned valid with no errors and 15 existing warnings.

## Review notes

- **Standards:** The state-machine skeleton kept P0 in `slots/rank.rs::deciding` and sent reclassification through the existing `Left` and `BecomesStartable` events. Review caught an overbroad reclassification that would replace a grant after an ordinary pictured pick. `Seen::specified` now limits the transition to the specified case, and the old history fixture passes unchanged. No open Standards findings.
- **Spec:** Verified both qualifying slot passes, preserved cross-project guarantee precedence, and checked the original design queue symptom at `docket capacity`. No approved-pick or merge-evidence rules changed. No UI or live launch was in scope. No open Spec findings within the brief.
- **Risk:** Level-4 evidence for wait-history behavior: the CLI fixtures use real temporary Git repositories and replay the append-only wait journal across reads. No new journal fields, events, or JSON values. `Why::Tier(Priority)` still explains a shared grant decided by P0. No live Herdr or combined #471 run.

### Who can set P0

P0 is the ticket's numeric `priority: 0`. `docket new … --priority 0` and `docket update ID --priority 0` accept it without an owner check. Anyone who can edit the ticket file can also change it. The scheduler reads `ticket.priority` directly. The CLI write fixture confirmed that ordinary `update` can write `0`. Owner-only P0 is policy, not enforced by Docket. Sustained P0 traffic can delay other shared work. Enforcing owner-only priority needs an authenticated owner write path and a check against direct file edits, or a separate trusted owner mark that the scheduler reads instead. No such change was made here.

### Integration with #471

- Keep P0 as the sort rule **before** candidate traversal. In #471's `rank.rs:124–130` and `:165–167` (`4a4d1cb6f2604410c50f746301922071970a1261`), admission checks each sorted candidate **before** granting or consuming capacity. A collision-blocked P0 waits. The next admitted job can use the slot.
- In this branch, `reading.rs:520` and `:646–652` change whether the old job can stay. #471 changes the surrounding `observe` call at its `reading.rs:780–796` to pass `must_redeem`, and changes the earlier event selection at `:570–611`. Keep both the `open.stays` check and #471's `must_redeem` and start-evidence rules. Its `lifecycle.rs:83` releases an unused reservation on `Granted + Left`; `:102` protects an already-redeemed `Launching` job from `Left`. The two branches share this area, but the combined code was not run.

## Final gate

The cached integration tip still matched `40833877aa09603d4933ec455ff2bb578aa23583`. No merge was needed. The worktree was clean at `ba7deb987d6506a97bec3b721bf1c82d0487702d`. Commits: `ce80d0b9e7ad82c51012f04ab25abc585c5f8121` (P0 rank) and `ba7deb987d6506a97bec3b721bf1c82d0487702d` (specified-design queue).

Run from `~/dev/utils/docket`:

```sh
timeout 6000 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-nwi.28 --gate-timeout 5400 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

The single recorded command is `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. `gates.json` records exit 0 at the passing HEAD. Herdr terminal `t4wr` exited 0:

```text
check_gate docket-nwi.28: ok
gates feat/docket-nwi.28-p0-first: ok
```

No interactive test sessions, previews, or scratch windows were started. Publication and integration with #471 remain with the coordinator.
