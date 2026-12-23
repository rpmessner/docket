## Summary

Tickets: docket-p9m.19.13
Design: None: nothing a user sees changes.

A build held back by a file collision now says so. Before, `docket capacity --json` showed free slots, nothing next and nothing waiting, and `ready --go` said `unclaimed`; the reason was only in the wait history file.

```diff
 docket capacity --json   waiting[]
   ranked rows                 ticket, project, job, place, ahead   (unchanged)
+  collision-held rows         ticket, project, job, held_by        (after the ranked rows; no place, no slot)
 docket ready --go --json
-  pickup: unclaimed
+  pickup: waiting_for_slot, held_by {…}, why: "<readable reason>"
+  excluded.held_by_collision   # optional count
 held_by
+  {kind: exact_overlap,      blockers: [Blocker], unknown: [Blocker]}
+  {kind: unknown_footprint,  candidate: bool, blockers: [Blocker]}
+  {kind: unavailable_roster, missing: [target | target_tip | pull_roster | build_roster]}
+  Blocker {source, head?, paths?}
```

The text form of `ready --go` prints the reason under the ticket. The fields are additive, and the consumer contract stays at version 1. Grant rules don't change.

## Evidence

- **Before:** the CLI test with an unpublished overlapping build showed `free: 2`, `next: []`, `waiting: []`. Suppressing the projection reproduced the same for an unknown footprint and an unavailable roster.
- **After:**
  - All three verdicts show in both outputs, and an ordinary slot wait keeps its place, ahead list and pickup.
  - The tests also cover a legacy journal, and clearing `held_by` when a verdict turns advisory.
  - The slots tests (75) and contract tests (3) pass.
  - The collision model's seeded faults were each caught.
  - The collision check and the gate pass at the head.
- **Not verified:** dispatch reading `held_by`; that's docket-nwi.47.

## Merge Danger

**Door:** two-way

**Blast Radius:** slot-reading

`ready --go` reads the last ranked journal, so after upgrading, run `docket capacity` once to show holds on older entries. The pickup marker is stored apart from admission evidence, so it never replays a handoff.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
