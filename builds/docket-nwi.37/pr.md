## Summary

Tickets: docket-nwi.37
Design: None: nothing a user sees changes.

A first build (`new` or `design_round`) that stops without a report rejoins the slot line by itself once its terminal is gone. Before, it waited for a coordinator ask that never came, so the ticket sat outside the line.

```diff
 slot lifecycle
-  NotStartable + BecomesStartable => Waiting
-  Stopped + BecomesStartable => refused (NeedsAsk)
+  NotStartable | Stopped + BecomesStartable => Waiting
 reader, on the read after the slot is freed
+  stopped new/design_round job
+    and ticket startable, terminal gone, report count known to be 0
+    -> rejoins as its original kind
   live terminal, unreadable reports, or any report -> stays out
   finishing jobs and --self -> still need an explicit ask
 docket capacity --json
+  excluded.unclaimed: approved unclaimed tickets outside the line with no live grant
   excluded.waiting_for_slot: only tickets with a ranked waiting entry
```

## Evidence

- **Before:** the CLI fixture for `startable, waiting, granted, started, freed` left the ticket out of `capacity.waiting` (`waiting: []`). Separate checks showed a reported design round regranted without a question, and `waiting_for_slot: 1` with an empty line.
- **After:**
  - The fixture shows the ticket waiting again and granted when a slot opens.
  - A reported round stays out.
  - An owner rejection still allows a new design round.
  - Under enforced collisions, the retry gets a new admission while an overlapping rival stays blocked.
  - 66 slot, 33 stalled and 28 unit tests pass.
- **Model checks:** the slot model (an archived overlay, 893,872 states) passed every assertion after the count update. The collision check passed all 8 searches.
- **Not verified:** a real Herdr session.
- **Known limit:** any earlier numbered report still suppresses the automatic retry.

## Merge Danger

**Door:** two-way

**Blast Radius:** slot-grants

A wrong rejoin could grant a slot to a ticket whose build is still around. The terminal, report and startable checks guard it.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
