## Summary

Tickets: docket-nwi.32
Design: None: nothing a user sees changes.

A released `--self` slot is free again once its terminal closes. Before, a turn that started without a grant still counted as owning a self slot, so the slot stayed taken.

```diff
 Record::holds_self
-  Running and job is SelfBuild
+  Running and job is SelfBuild and the start consumed a grant
 standings
-  Running SelfBuild -> Standing::SelfBuild
+  holds_self() -> Standing::SelfBuild
 terminal stops -> existing Running + Freed => Stopped transition (unchanged)
```

## Evidence

- **Before:** `a_released_self_slot_is_free_after_its_terminal_closes` ran the real binary with a fake Herdr roster, took the self slot, released it while the terminal worked, then closed the terminal. `docket capacity` read `running 1, free 0`.
- **After:** the same test reads `running 0, free 1`, with the working turn counted once and flagged ungranted while it ran. All 59 slot command tests and all 8 collision searches pass.
- **Not verified:** a real Herdr session; native macOS.

## Merge Danger

**Door:** two-way

**Blast Radius:** slot-grants

An ungranted self turn no longer holds a slot after it stops; a granted one still does. No history format, ranking or admission change.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
