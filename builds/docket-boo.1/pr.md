## Summary

```text
docket_core::ticket_state::decide(facts) -> state, reason, cause, started_at, round
  first matching row of docs/specs/home.md decision 3 wins
  (rows 1-6, 12-18 here; PR and slot rows 7-11 come with docket-boo.2)
docket ticket-state [--all-projects] [--json]     read-only: writes no slot record, sends no notice
  {observed_at, herdr:{status, last_observed_at, age_seconds}, slot_history_error,
   projects:[{root, error, warnings, tickets:[{id, title, backlog, state, reason, cause, started_at, age_seconds, round}]}]}
  state: building | finishing_up | on_deck | blocked | stuck | needs_approval   (Backlog: backlog=true, state=null)
```

Tickets: docket-boo.1

Docket's views each decide a ticket's state with their own rules, so they disagree. This adds the one place the Home epic reads, and a command to see its answer. No view uses it yet; nothing a user sees changes.

Clocks start only from saved records. When Herdr doesn't answer, the command says so and calls nothing Stuck just because a build can't be seen. Until docket-boo.2, a ticket with an open pull request shows by its saved stage (row 13), for example "At merge approval stage".

## Try it

`docket ticket-state --all-projects` lists every open ticket with its state, reason and age. Compare a few with what you know; run it twice and nothing in docket changes.

## Evidence

- **Before:** no shared state decision; `cargo test -p docket-core --lib ticket_state::tests` failed its table, clock and Herdr cases against a stub, and the CLI test failed because the command didn't exist.
- **After:** case-table tests for every owned row and each pair of neighbouring rows that can both match, test-clock boundaries (45 min, 30 min, 2 h), missing start times, the last Herdr reading and a cold read, and a repeat-run test against a history large enough to trigger a checkpoint write (none written). A live run read 165 open tickets in 8 projects with no errors; with Herdr's socket unreachable it reported `unavailable` and no Stuck tickets. `scripts/gate.sh` passed at the pinned head.
- **Board baseline for check 9 (scratch window, not your data's live view):** All projects opens in 1,709 ms cold and 40 ms warm (medians), on a 687 MB copied history with Herdr off, load average about 16 with other builds running.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

A new module and a read-only command; no view, ranking, hold or claim changes. The command reads slot history through the passive entry point, which never saves a checkpoint.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
