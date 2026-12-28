## Summary

Why 22 build-slot grants lapsed unused in the first live week. A research note only: no code, settings or slot records change.

```text
notes/2026-12-27-research-slot-grant-lapses.md   # each lapse with its grant, deadline and lapse times, grouped by cause
```

| Cause | Lapses |
| --- | ---: |
| Launch blocked (a design round given a build grant; two step-ups hit runner credit or an incompatible relaunch) | 3 |
| The work no longer needed a worker (report already accepted; fix done by hand and republished; a coordinator takeover) | 5 |
| A session reopened 14 s after the grant, but no start was recorded | 1 |
| Unknown: overlapping launches or a coordinator handoff, with no proof of why | 13 |

No delivery receipt was kept for any of the 22 notices. Three grants after the cutoff (docket-nwi.63, .64 and .65, moved to Backlog moments after their grants) were logged as "left", not lapsed, and each later started on a fresh grant.

Proposed next steps: record whether each grant notice reached its coordinator and how the coordinator responded, before changing the ten-minute expiry. Check that accepting a report or taking over a fix no longer leaves a stale request for a slot.

Tickets: docket-nwi.66

## Evidence

- Same snapshot as docket-nwi.22 and docket-nwi.63 (SHA-256 `136425aa…4133`).
- A verifier runs the note's embedded replay: 22/22 rows, the cause counts, and the three post-cutoff withdrawals and later starts all match.
- Full gate passed at ecd14556.

Nothing a user sees changes, so there is nothing to try.

## Merge Danger

**Door:** two-way

**Blast Radius:** docs

One research note.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
