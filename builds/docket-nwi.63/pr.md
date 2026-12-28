## Summary

Why build-slot waits ran long in the first live week. A research note only: no code, settings or slot records change.

```text
notes/2026-12-27-research-slot-wait-tails.md   # causes of each long tail, evidence, rerunnable replay
```

The cause is full capacity. For every project that missed the 10-minute target, at least 95% of the time in its p90 tail fell in reads under 60 s apart that found no slot free before ranking.

| Job | p90 | What the history shows at the p90 |
| --- | ---: | --- |
| Docket new | 5 h 8 min | Full for 4 h 52 min; other jobs took openings for 212 s; a lapse pause took 723 s. |
| Docket design round | 8 h 20 min | Full for 7 h 21 min; the rest was other grants, longer read gaps and a short pause. |
| Skills new | 1 h 9 min | Full for 1 h 7 min; other jobs took openings for 112 s. |
| Foreman new | 53 min | Full for 52 min; other jobs took openings for 64 s. |
| Dotfiles new | 43 min | Before the capacity journal; a replay of starts and finishes shows the slots in use throughout. |
| Dotfiles fix round | 3 h 5 min | Full at every read that covered it. |

Missed grants and slow redemption were minor: 22 grants lapsed unused, and grant-to-start p90s were 76–90 s.

Proposed next steps, in order:
1. Break "full" down by working turns, launches and reservations, and grants not yet redeemed, before changing anything.
2. Trace notice delivery and redemption for the grants that lapsed unused.
3. Record failed and missing capacity reads separately, then repeat the week's measurement after any change.

Tickets: docket-nwi.63

## Evidence

- The installed `docket capacity report --json`, run on isolated projections, reproduces all five project p90s and the six job-kind p90s. The snapshot's SHA-256 matches docket-nwi.22's.
- A verifier reruns the note's embedded replay on untouched copies: all six tail rows, all five project p90s, and the 95% result for all four tails match.
- Full gate passed at 92eced7f (fmt, clippy, no-desktop, tests, deny, lint-floor, guard-text, script-tests, mac-tests).

Nothing a user sees changes, so there is nothing to try.

## Merge Danger

**Door:** two-way

**Blast Radius:** docs

One research note.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
