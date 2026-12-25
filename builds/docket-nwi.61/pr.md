## Summary

Tickets: docket-nwi.61

A build whose agent died no longer counts as running or holds a slot. Docket lists it as stalled, with the reason, so the coordinator recovers it.

```diff
 Terminal::build (crates/docket-core/src/herdr.rs)
   Some("done" | "idle") => Ended
   Some("blocked")       => Blocked
   Some("error")         => Error
+  None if agent_dead    => Dead
   _                     => Building   # working, plain programs, unknown words
```

A terminal is marked dead only when all of these hold:
- It has no agent status.
- Its only program is the shell it was opened with.
- It is at least 5 minutes old, so an agent that hasn't reported yet isn't dead.
- The ticket's loop record still says the `build` stage.

Anything unclear keeps today's reading, Building.

What reads the new state:
- The running count, `building_ids` and the slot `working` set count only Building, so a dead build gives its slot back at once, the same way an idle agent does today.
- The stalled list names the terminal: "agent in tN died; the terminal is a bare shell".
- The pickup is the existing `build_error` value, so the consumer contract is unchanged.
- The window shows the build under Attention.

A build whose agent ended while the coordinator runs its publish keeps counting, because its loop stage is past `build`.

## Evidence

- New tests in `herdr.rs`:
  - `restored_bare_shell_in_build_stage_reads_as_dead`
  - `dead_build_stops_counting_and_is_listed_with_its_reason` (running count, live build IDs, stalled reason)
  - `plain_program_without_status_still_reads_as_building`
  - `just_started_build_without_status_is_not_dead`
  - `unclear_cases_keep_the_building_reading` (reported status, coordinator stage, busy shell)

  Before the fix, the red state was a compile failure: the `Dead` turn did not exist.
- A live bare shell restored after the 2026-12-25 reboot has the shape the check expects: argv equals the foreground argv `['/usr/bin/zsh']`, and its status is null.
- `verify-slots` and `scripts/gate.sh` pass at `68e715e2`. Nothing needed to change in the verify-slots model or the grant rules.
- Not verified end to end on a scratch build: the real Herdr path through the loop read from the worktree folder is covered by unit tests and code reading.

## Merge Danger

**Door:** two-way

Docket only reports a dead build, and it never stops a terminal. If the check is wrong, a healthy build in its build stage that has fallen back to its own bare shell for 5 minutes would lose its slot. A plain program, a busy shell or any reported status keeps the slot.

**Blast Radius:** slots

Every repo's running count and slot count read this state.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
