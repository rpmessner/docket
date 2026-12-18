## Summary

Tickets: docket-f9v
Design: None: nothing a user sees changes.

When a coordinator takes over a ticket after its build terminal is gone (for example to fix a sent-back pull request itself), `docket check` said "claimed, nothing running", the same as a stale claim, and the window raised the needs-you claim. The coordinator now records the takeover in the build loop, and docket treats the ticket as that coordinator's build while its terminal is live.

```text
builds/<id>/loop.md
  - Taken over: 2026-12-18T10:00:00Z by coordinator t2j6     (at most one)
docket doc takeover <id>      writes it; refuses unless HC_TERMINAL_ID is a live role=coordinator
                              terminal, the ticket is in_progress and not yet taken over
self-build lookup (herdr.rs)
  live build terminal        -> building
  else takeover + live coord -> building (that coordinator)
  else                       -> claimed, nothing running   (unchanged)
```

## Evidence

- `coordinator_takeover_is_building_while_coordinator_is_live`: a build-authored loop with a dead build terminal and a live coordinator reports "claimed, nothing running" before the takeover line (failing first); after it, `check` is clean, `ready` shows no stale claim, the graph node is building and `stalled` counts it as building on the coordinator's terminal; with the coordinator gone it reports stale again.
- `doc_takeover_writes_the_line_only_from_a_live_coordinator`: refused without `HC_TERMINAL_ID`, from a non-coordinator terminal, for an open ticket and a second time; accepted from the live coordinator.
- `taken_over_line_names_the_coordinator_and_rejects_bad_lines`: bad time, missing coordinator, bad address and duplicates are refused.
- Real binary in a scratch repo with a fake Herdr: `docket doc takeover x-1` appended the line and `check` stopped reporting `x-1`.
- Full gate recorded with closeout at the head.

The dispatch skill still has to write the line when a coordinator takes over; that's a skills change.

## Merge Danger

**Door:** two-way

**Blast Radius:** stale claims

A new optional loop line and a `takeover` field in `doc show loop --json`; older dockets ignore the line.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
