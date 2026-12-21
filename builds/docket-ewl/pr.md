## Summary

Tickets: docket-ewl
Design: None: nothing a user sees changes.

A coordinator that builds a ticket itself (no `ticket=` build terminal) now counts as building while its terminal is live, so the ticket stops showing as a stale claim or stalled.

```text
in_progress ticket T is building in coordinator C when
  builds/T/loop.md is a regular file that parses, with
    - Author: coordinator
    - Coordinator: C
  and C is live in the Herdr snapshot (idle or working)
  and no ticket=T terminal already claims T
otherwise
  unchanged: stale_claim / "claimed, nothing running" / stalled
```

One shared rule in `docket-core` (`herdr.rs`, `loop_record.rs`) backs `ready`, `check`, `stalled`, `graph`, `ages`, `remote`, triage and the window. Build capacity slot counts and offline-Herdr behaviour are unchanged.

## Evidence

- **Before:** `coordinator_self_build` tests failed at each seam: core (`None` vs `Some(Build { terminal: "t2j6" })`), CLI (`stale_claim` true), window (`stale_claim` asserted false).
  **After:** core lib 108 passed; CLI `graph` 6 and `stalled` 18 passed; window `coordinator_self_build_clears_stale_claim_and_stalled` passed, each covering coordinator live, finished or absent, and Herdr unavailable.
- Read-only probe of the built CLI against the real main checkout: a live coordinator self-build dropped out of `claimed, nothing running` and showed in `stalled --json` as building in its coordinator; an ordinary build without `Author: coordinator` stayed a stale claim.
- Full gate recorded with closeout.

## Merge Danger

**Door:** two-way

**Blast Radius:** accounting

Only `in_progress` tickets with a coordinator-authored loop and a live coordinator change classification. A malformed or symlinked loop file is ignored.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
