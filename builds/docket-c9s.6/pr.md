## Summary

On an unapproved ticket's Work approvals row, today's Queue counts stay and a muted line under them says what approving it now would do. An approved ticket keeps its real place and gets no hint. The forecast never reserves a place.

```diff
 Queue   2 waiting · 0 free
+        If approved now: #3 in line      (or: slot available / still blocked)
```

Tickets: docket-c9s.6
Design: docket-c9s.6 docket-q-51cf7aa76330f6bc d545f2d616d9d7bfe98b8d070ef152d4bfa193a6a0e860cecbfe987688fbb857 Separate hint
Visual change: docket-c9s.6/slot-free-1198-dark: An unapproved row says "If approved now: slot available" under its counts.
Visual change: docket-c9s.6/slot-free-658-light: The same in the narrow light window.
Visual change: docket-c9s.6/would-wait-1198-dark: An unapproved row says "If approved now: #3 in line"; the approved row keeps its real place.
Visual change: docket-c9s.6/would-wait-658-light: The same in the narrow light window.

```text
window slot read
  read_prepared(history, snapshot)          # the real rank, unchanged
  for each row under "Needs your decision"
    forecast = rank again with a hypothetical approval at now
             -> Starts | Place(n) | Blocked
  nothing appended, nothing granted
```

- `crates/docket-core/src/slots/reading/forecast.rs` (new) reuses the ranker; history is replayed once per read and shared.
- Only the rows the owner sees are forecast (`repo.new_tickets()`); coordinator reads never compute it.
- A Backlog ticket reads as Ready once hypothetically approved, so it isn't always "still blocked".

## Try it

Open Work approvals with at least one ticket under "Needs your decision". Under its Queue counts a muted line reads "If approved now: …". Approved rows show no such line.

## Evidence

Tests, red then green (shown by forcing the forecast to `Blocked` or disabling the hint):

- `crates/docket-core/tests/forecast.rs`: `a_free_slot_forecasts_that_it_starts_at_once`, `a_busy_machine_forecasts_the_place_the_ranker_gives`, `a_ticket_the_ranker_cannot_admit_stays_blocked`, `an_already_approved_ticket_has_no_forecast`, `forecasting_reserves_nothing_and_leaves_the_real_read_unchanged` (each compares with the place the real ranker gives once approved)
- `slots::window::tests::window_read_forecasts_an_approval_without_logging_or_granting_it` (a Backlog ticket outside "Needs your decision" gets no forecast)
- `queue_hint_sits_muted_under_the_counts_of_unapproved_rows_only` (1198 and 658)
- verify-slots: pass.

Cost, measured on a copy of this repo's 620 tickets (debug build): the forecast adds about 0.01 ms per read on the real tickets, 7–9 ms with 200 synthetic rows and 15–25 ms with 500.

Pictures are from the real build in a private headless Sway with made-up data.

Captured: f0b9d14a47ba9e59f39e7d67f58d98aa525ff9bc 132308696b8f069d011de82723811db17445c2b6

Final gate: `scripts/gate.sh` through `closeout.py gate`, passing at 13230869.

## Merge Danger

**Door:** two-way

**Blast Radius:** slots

Read-only use of the slot ranker from the window; grant rules and the ranker's behaviour are unchanged. `SlotReading::Ranked` now boxes its `Reading`.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
