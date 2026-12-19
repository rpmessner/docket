## Summary

Tickets: docket-oqc
Design: None: nothing a user sees changes.

A Go ticket labelled `wayfinder:map` now gets pickup `map`, as its children already do. It sends no ready notice, never waits for a slot, and so is never launched as a build by mistake. This was reported from skills map sk-52z.

```diff
 pickup.rs
-  MAP_LABELS = [wayfinder:research, wayfinder:prototype, …]
+  MAP_LABELS = [wayfinder:map, wayfinder:research, wayfinder:prototype, …]
   # drives Pickup::at, the ready-notice filter, slot-wait exclusion, stalled accounting
 stalled.rs map_epic(ticket)
+  if ticket has wayfinder:map: return ticket's own ID
   walk ancestors for wayfinder:map
```

## Evidence

- `wayfinder_map_ticket_is_map_pickup_naming_itself` failed first (`left: "waiting_for_slot"`, `right: "map"`), then passed. It covers three cases:
  - the map ticket gets `map` and names itself;
  - its `wayfinder:research` child is unchanged;
  - an unlabelled Go ticket is unchanged.
- The `docket-cli` and `docket-core` suites pass.
- The full gate is recorded with closeout.

## Merge Danger

**Door:** two-way

**Blast Radius:** pickup

Only tickets labelled `wayfinder:map` change. In `docket stalled --json`, such a ticket's `map` field is now its own ID.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
