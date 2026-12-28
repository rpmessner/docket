## Summary

What held the build slots when capacity was full in the first live week. A research note only: no code, settings, limits or slot records change.

```text
notes/2026-12-27-research-slot-capacity-holders.md   # holder shares per full interval, with a rerunnable replay
```

- Working builds held the slots: 97.8% of occupied slot-time across the full intervals in all six long-wait groups (81.8% to 100% in each). The rest was mostly older grants with no redemption marker (1.8%), unknown state (0.2%) and coordinator builds (0.1%).
- No measured slot-time was spent launching or starting builds.
- Before the capacity journal existed, a replay of starts and finishes points the same way (96.4% working builds), though that estimate can't rule out total changes between grants.

Recommendation: try spreading out batches of approvals and non-urgent finishing work on comparable busy days, keeping the total and ranking unchanged. Measure the same slot-wait p90s, plus the time from ready to grant, so delay isn't just moved earlier. Unused grants are investigated separately (docket-nwi.66).

Tickets: docket-nwi.65

## Evidence

- The snapshots are byte-identical to docket-nwi.63's copies, and the wait snapshot's digest matches docket-nwi.22's.
- A verifier runs the note's embedded replay. It reconciles 80,895 full intervals with the 25 published rows and the exact-p90 results.
- Full gate passed at 4d092bf3.

Nothing a user sees changes, so there is nothing to try.

## Merge Danger

**Door:** two-way

**Blast Radius:** docs

One research note.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
