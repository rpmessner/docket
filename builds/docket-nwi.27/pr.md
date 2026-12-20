## Summary

Tickets: docket-nwi.27
Design: None: nothing a user sees changes.

docket never runs more builds than your build limit. Before this, a granted build seen idle at its first turn freed its slot, the slot went to another ticket, and then the first build's same turn turned out to be working: two builds on one slot. Found by nwi.15's formal check.

```diff
 slot lifecycle (docket-fsm table)
   granted -> seen working at turn 0          -> Running
-  granted -> seen idle at turn 0             -> started + freed   (slot can be granted again)
+  granted -> seen idle at turn 0             -> Starting          (grant used, slot still reserved)
+  Starting -> same terminal and turn working -> Running           (no second start, no ungranted warning)
+  Starting -> done / blocked / exit          -> slot freed
```

`capacity --json` takes `free` from the same occupancy count that ranks grants, so the two can't disagree.

## Evidence

- **Before:** nwi.15's `an_idle_launch_and_a_waiting_grant_share_only_one_slot` failed at 9d4c274f (total 1: Pear granted while Apple ran).
  **After:** it passes, with a second test that holds the reservation across repeated reads and frees it when the turn ends. 275 focused tests pass (36 CLI slot, 195 core, 24 history, 3 lifecycle, 17 rank), including nwi.25's self-fix replay.
- One existing test's expectation changed, by agreement: `an_idle_launch_keeps_its_grant_for_its_first_working_turn` expected `free=1` while idle, which was the bug; it now expects `free=0`. Its other checks are unchanged.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at 05125464 on base 9d4c274f.
- Nothing to try by hand: the race needs two builds starting together.

## Merge Danger

**Door:** two-way

**Blast Radius:** build slots

Slot allocation for every project on this machine. A build that stays idle keeps its slot until its turn ends; the existing stall warnings cover that case.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
