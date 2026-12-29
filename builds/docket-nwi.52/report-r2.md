# docket-nwi.52 report, round 2

Head: `abd9b73d` on `fix/docket-nwi.52-turn-zero-idle`. Not pushed.

## What changed
Merged cached `origin/main` (contains "Merge pull request #591") as `38a33fe1`, then one follow-up fix commit `abd9b73d`.

The fix itself is unchanged from the accepted round: the slot reader keeps a redeemed slot through a turn-zero idle report (`TurnEvidence::Startup`, `reading.rs` `turn_evidence`/`event`), and a build that worked and then went idle still frees its slot.

## Merge
One file conflicted: `crates/docket-core/src/slots/reading.rs`, in `turn_evidence`'s `Launching` branch.
- My side replaced `TurnEvidence::InitialIdle` with `Startup`. Main (docket-nwi.46) added a `!seen.owner_stopped` filter to `InitialIdle`.
- Resolution: dropped the `InitialIdle` arm and applied main's owner-stop filter to `Startup` in that branch.
- Nothing else conflicted. `collision_writes.rs`, `slots/reading/capacity_model.rs` (the collision model) and `history.rs` merged automatically, and no model fixtures needed regenerating.

## Regression found by the gate, and fixed
After the merge, `slots.rs::owner_stop_frees_the_slot_for_the_next_ticket` (from docket-nwi.46) failed. An owner-stopped build still in `Starting` with a turn-zero idle report hit my `StillStarting` rule, which returned no event, so the owner stop never freed the slot.
- Fix (`abd9b73d`, one line): the `StillStarting` rule applies only when `!seen.owner_stopped.contains(ticket)`. An owner stop now falls through to `Freed`, then `OwnerPaused`.
- Both sides' behaviour holds: startup idle keeps the slot; owner stop frees it.

## Evidence
- Focused: `docket-core --lib slots` 40 passed. `slot_lock` 4 passed, including `startup_idle_keeps_the_redeemed_slot` (the bound holds), `idle_after_working_frees_the_slot` (really-worked-then-idle frees) and `readers_arriving_mid_read_cannot_give_the_slot_out_again`. `slots.rs` 112 passed, 5 of 5 runs.
- `verify-slots.sh`: passes.
- `verify-collisions.sh`: collision model 410204 states, 14 passed.
- Final gate at `abd9b73d`: `gates fix/docket-nwi.52-turn-zero-idle: ok`. The two earlier attempts at this head failed on flakes unrelated to this change:
  - `slots.rs::parking_releases_a_grant_and_running_builds_still_count` failed once under gate load (`gate-fail-3.log`) and passed in isolation and in five full runs of the file. I did not find the cause.
  - `scripts/test_collision_report.py::test_sample_trials_both_heads_against_recorded_tip_without_writing_to_repo` saw a transient git `objects/maintenance.lock` (`gate-fail-4.log`). I did not touch that script.
  - The third run was green. The 3rd gate run is the recorded one.
- Gate command list, in order:
  1. `env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 timeout 900 bash .agents/skills/verify-slots/verify-slots.sh`
  2. `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`

## Review notes
- Standards: one-line change, in the reader per the brief; no launcher change, no new abstraction.
- Spec: the pinned startup sequence holds its bound; a build that worked then idled still frees; owner stop (nwi.46) still frees a Starting build. Grant IDs, expiry and redemption are untouched.
- Risk (concurrency/persistence): no history format change. The only added condition is a guard that makes the reader free sooner for an owner-stopped ticket.
- Unverified: the cause of the one `parking_releases…` gate failure. Two flakes are worth a ticket if they recur.
- Discovered work: none filed.
- Test terminals t7zd, t7zf, t7zg and t7zh were gate runs and have all exited.
