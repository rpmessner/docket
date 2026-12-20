## Summary

Tickets: docket-nwi.24
Design: None: nothing a user sees changes.

A slot grant is matched to the terminal turn that used it, so a quick round or a launch first seen idle no longer looks like a lapsed grant or an ungranted start.

```diff
 fix-round grant
+  saves the stopped terminal's address, creation time and turn
 capacity read
-  never saw `working` before the round ended   -> lapsed
+  same labelled terminal, turn advanced        -> started, then freed
 new launch first seen idle at turn 0
-  first working turn                            -> ungranted start (second Go -> start sample)
+  first working turn on that terminal          -> continuation of the grant
```

## Evidence

- **Before:** `a_fix_round_ended_between_reads_uses_its_grant` read `startable, waiting, granted, lapsed`; the idle-launch test warned of an ungranted start.
  **After:** `startable, waiting, granted, started, freed`; the first working turn continues the grant, and a later ungranted turn still warns.
- With #430 (docket-nwi.25) merged in: a self fix round still keeps its slot while the original pull request is open, until a new report.
- 272 slot tests pass on the merged head (CLI slots, core unit, history, lifecycle, rank).
- Herdr's `terminal.get.turn` ("goes up each time the status leaves working") and `created_ms` confirmed on a real terminal.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at d0cad506 on base 7eb28887.
- Nothing to try by hand: it shows only when a round ends between two capacity reads. The end-to-end cases use the real CLI against a stand-in Herdr, not live agents.

## Merge Danger

**Door:** two-way

**Blast Radius:** slots

Running counts, design rounds, other finishing jobs and `--self` are unchanged. A wrong match would free a slot early or late, never block a build.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
