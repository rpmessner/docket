## Summary

Tickets: docket-pvj
Design: None: nothing a user sees changes.

Go tickets on a wayfinder map (labelled `wayfinder:research`, `wayfinder:prototype`, `wayfinder:grilling` or `wayfinder:task`) are decisions the map's coordinator works through, not builds. Today they show as `unclaimed`, take a build slot, count as slot waits and send `[docket] ready` wakes. Now:

```diff
 Pickup::at(ticket)
   … existing checks, WaitingForUndo
+  if the result would be Unclaimed and the ticket is map work -> Map ("map")
   else Unclaimed
```

Map tickets are not counted in `capacity` or listed in `next`, not reported as slot waits, and get no ready wake from the window or the remote path. Unlabelled tickets, other pickups and the `wayfinder:map` epic itself are unchanged. In the Go queue the pickup cell reads `map` through the existing label slot; no layout change.

## Evidence

- `wayfinder_work_is_map_pickup_not_a_build_slot` (CLI):
  - a labelled Go ticket shows pickup `map`, is absent from `--unclaimed` and from `capacity` `next`, and isn't a slot wait at `build-limit 0`;
  - an unlabelled Go ticket is unchanged.
- `wayfinder_go_sends_no_ready_wake` (window): filed together, only the unlabelled ticket appears in a `[docket] ready:` line.
- Mutation checks:
  - disabling the map branch fails both tests;
  - removing the stalled exclusion fails the CLI test.
- The full gate is recorded with closeout at 96ee46db.

## Merge Danger

**Door:** two-way

**Blast Radius:** Go queue

`ready --go --json` gains the pickup value `map`. The skills' `go-state.py` should treat it as not buildable; the skills coordinator has been told (sk-ko3). `docket stalled` still lists map tickets as having nothing working on them, as before.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
