## Summary

Tickets: docket-p9m.19.14
Design: None: nothing a user sees changes.

Ticket and build records no longer hold builds back. You decided (docket-q-98bfa5d04f8c8b4a) that `tickets/` and `builds/` paths never collide. And an open pull request whose changed files the forge lists in full now has a known footprint, not an unknown one.

```diff
 collision footprint of an open pull request
-  local Git can't produce the pinned diff        -> unknown (blocks everything)
+  use the forge's complete file list from the same read  -> known paths
+  list missing, truncated, or a rename without its old path -> still unknown
 every build and pull request footprint
+  paths under tickets/ and builds/ are left out (records never collide)
+  incomplete evidence is never mistaken for an empty footprint
```

A code overlap still blocks, as before. The collision spec cites your decision.

## Evidence

- **Before:**
  - a records-only pull request blocked a disjoint code build: `next: []`, `UnknownFootprint { candidate: false, blockers: [#425] }`;
  - a new build with unknown paths reproduced foreman's `candidate: true` refusal;
  - an overlap only on `tickets/` got `ExactOverlap`.
- **After:**
  - those pass, so a records-only scope is granted, complete and empty;
  - an exact code overlap still blocks, and an unreadable pull list stays unknown;
  - the slots tests (76), collision tests (5) and the focused model (14) pass;
  - seeded faults were each caught;
  - the collision check and the gate pass at the head.
- **Not verified:** live foreman or GitHub; fake forge and Herdr were used.

## Merge Danger

**Door:** two-way

**Blast Radius:** collisions

Only a verified complete file list can narrow a pull request's claim. The journal format is unchanged; replays of old paths are rechecked against the non-record scope.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
