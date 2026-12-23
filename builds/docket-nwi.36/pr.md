## Summary

Tickets: docket-nwi.36
Design: None: nothing a user sees changes.

An open choice or confirmation question on a ticket waiting for its design round no longer drops it from the slot line. Only a pending design pick does, and `docket ready --go` now says why.

```diff
 ticket waiting for its design round
-  any open question         -> drops out of the slot line (the next ticket moves up)
+  choice or confirm question -> keeps its place
+  pending design pick        -> out of the line; ready --go says
+                                "Out of the slot line: waiting for the owner to pick a design."
+  design pick withdrawn      -> back in the line
```

The ready JSON is unchanged: a pending pick still reports `needs_design` with `why: pending`.

## Try it

After installing, run `docket ready --go` in a repo with a pending design pick: that ticket says it's out of the slot line, waiting for your pick.

## Evidence

- **Before:** `waiting_design_round_in_place` failed both ways: the ticket under a question disappeared, and the second ticket moved to first. The explanation line was missing.
- **After:** the tests pass on real commands in scratch repos:
  - bin (23), slots (70), read (2) and consumer contract (3);
  - choice and confirmation keep the whole ranked line;
  - a design pick removes the ticket, and withdrawing it restores the ticket.
- **Gate:** passed at the head.

## Merge Danger

**Door:** two-way

**Blast Radius:** slot-line

No change to slot transitions, ranking, question storage or the ready JSON contract.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
