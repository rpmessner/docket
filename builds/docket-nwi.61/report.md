# Report: docket-nwi.61

HEAD `68e715e2` on fix/docket-nwi.61-dead-agent (4 commits over d44c6720). Not pushed.

## Fix
`Terminal::build` could not tell a bare shell from a build, because a missing status fell into `Turn::Building`. A new `Turn::Dead` (herdr.rs) now covers a build terminal whose agent ended. The snapshot marks a terminal dead only when all of these hold:
- It has no agent status.
- Its only program is the shell it was opened with: the foreground is a known shell and its argv equals the terminal's single-element argv.
- It is at least 5 minutes old (`DEAD_AFTER_MS`), so an agent that hasn't reported yet is not dead.
- The ticket's loop record says the `build` stage. Later stages belong to the coordinator, where an ended agent is expected.

Any unclear case keeps Building: a plain program, a busy shell, a reported status, a missing or unreadable loop record, or a cwd that isn't the worktree.

Readers:
- **Running count and `building_ids`:** they only count `Turn::Building`, so Dead drops out of them.
- **Slot `working` set:** it is built from the same turn, so Dead drops out of it too.
- **Stalled list:** it gets `Accounted::AgentDead` with the reason "agent in tN died; the terminal is a bare shell".
- **Window:** it shows Dead as Attention.
- **Pickup:** Dead maps to the existing `build_error` value. A new pickup value would have changed the versioned consumer contract, and `serialized_pickups_match_the_versioned_declaration` caught that. The reason text carries the difference.

## Slot rule chosen
A dead build gives its slot back at once. It takes the same path as an idle or done agent today: no working turn, so `Freed`. This needs no change to grant rules and no verify-slots model change. A build whose agent ended while the coordinator runs its publish stays counted, because its loop stage is no longer `build`, so it reads as Building as before. Waiting for a coordinator confirmation would have needed a new release step.

One case to know about: a dead build whose loop stage is still `build` and whose coordinator is already publishing by hand would release its slot. That is the intended reading.

## Tests (all in `crates/docket-core/src/herdr.rs`)
- `restored_bare_shell_in_build_stage_reads_as_dead`
- `dead_build_stops_counting_and_is_listed_with_its_reason` (running count, `live_build_ids`, stalled reason)
- `plain_program_without_status_still_reads_as_building`
- `just_started_build_without_status_is_not_dead`
- `unclear_cases_keep_the_building_reading` (reported status, coordinator stage, busy shell)

All five passed on first run, because the `Dead` variant did not exist beforehand and the red state was a compile failure. I did not run a mutation check.

## Gates
The final gate command ran at HEAD `68e715e2` and printed `gates fix/docket-nwi.61-dead-agent: ok`. The command list was:
1. `env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 timeout 900 bash .agents/skills/verify-slots/verify-slots.sh`
2. `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`

Earlier runs failed on a clippy `Result::ok` ban, the pickup contract test and `match_same_arms`. All three are fixed.

## Review notes
- **Standards:** one clippy-forbidden `.ok()` and one same-arms match were fixed. No new abstraction. The shell list is a small const.
- **Spec:** it covers all three red cases and the slot behavior. Docket only reports.
- **Risk:**
  - Shell detection depends on Herdr's `foreground` and `argv` for a restored terminal. I confirmed the shape on a live bare shell (`t2pm`: argv equal to foreground argv, status null).
  - The `Turn` ordering puts Dead below Building, so a live building terminal for the same ticket wins.
  - No wire change.
- **Unverified:** I did not reproduce a restored bare shell end to end on a scratch build, so the real-Herdr path through `read_loop` from the worktree cwd is only covered by unit tests and code reading. The verify-slots model keeps `Bare` as a fresh terminal, so it is unchanged.
- **Discovered work:** the 5-minute grace is a guess about reboot restores. If restored terminals report `created_ms` from the original launch, the grace is moot but harmless.
