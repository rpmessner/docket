## Summary

Tickets: docket-nwi.9
Design: None: nothing a user sees changes.

This is the core of build-slot allocation (spec `docs/specs/build-slots.md`). It lives in `docket-core`, with no IO and no clock. Nothing calls it yet: grants on read come in nwi.11.

```text
slots/
├── lifecycle.rs   # docket_fsm::machine!: 6 states, 9 events, all 54 pairs declared (refusals named)
├── rank.rs        # rank(jobs, occupied, settings, paused, last_start) -> Vec<Grant>, pure
│                  #   pass 1 guarantee: each unparked, unpaused project with waiting work and nothing running,
│                  #                     longest since last start first
│                  #   pass 2 shared:    tiers finishing > unblocker > unblock count > project order >
│                  #                     priority > size > time since Go > ticket ID (natural), under caps
│                  #   lending implicit: extra grants marked Lent
└── inputs.rs      # unblock_counts (blocked_by + ticket holds, depth 3, open Go only, no parents), go_clock, job()
```

```mermaid
stateDiagram-v2
  s0: Not startable
  s1: Waiting for a slot
  s2: Granted
  s3: Running
  s4: Stopped, slot freed
  s5: Done
  [*] --> s0
  s0 --> s1: becomes startable
  s1 --> s2: docket grants a slot
  s1 --> s0: blocked, held, Go removed or parked
  s2 --> s1: grant unused for 10 min
  s2 --> s0: blocked, held, Go removed or parked
  s2 --> s3: turn seen working
  s3 --> s4: turn ended, blocked, errored or quota
  s4 --> s1: coordinator asks for a round or resume
  s4 --> s5: reported or closed
```

## Evidence

The replay is nwi.7's recorded timeline, trimmed reproducibly. It runs at a total of 8, and the numbers are asserted exactly:

| | Go → start p90 (h) docket / skills / dotfiles | slot-wait p90 (min) docket / skills / dotfiles | idle minutes with work waiting |
| --- | --- | --- | --- |
| Lending off | 0.91 / 1.20 / 0.80 | 4.9 / 1.4 / 10.5 | 305.6 |
| Lending on | 0.91 / 1.20 / 0.80 | 0.0 / 0.0 / 9.7 | 0 |

- **Prototype match:** 666 of the prototype's 682 grants match to within 1 µs. The other 16 are pinned in the test. They come from the coordinator's choice of natural ID order, so xg4.3 comes before xg4.10, as in docket's Go queue.
- **Tests:**
  - nwi.7's 11 prototype tests, ported;
  - one case per tier;
  - the more-projects-than-total case;
  - reclaim before finishing work elsewhere;
  - paused projects and caps;
  - a proptest of the spec rules;
  - all 54 lifecycle pairs, with a pinned diagram.
- **Mutations:** each was caught, then reverted:
  - disabling hold edges failed the unblock test;
  - skipping the guarantee pass failed 9 tests;
  - forcing every pass-2 grant to Lent failed 11.
- **Gate:** the full gate is recorded with closeout.

## Merge Danger

**Door:** two-way

**Blast Radius:** none yet

This only adds code: a new public `slots` module and a read-only accessor for holds. There is no persistence, wire, settings or CLI change, and nothing calls it until nwi.11.

The replay fixture is 210 KB on one JSON line.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
