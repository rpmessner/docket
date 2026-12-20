## Summary

Tickets: docket-nwi.14
Design: None: nothing a user sees changes.

This implements build-slot spec decision 11, from the owner: docket refuses a new hold whose reason is a slot wait, so slot waits can't inflate unblock counts.

```diff
 hold_with_recheck(ticket, waits_on, reason)   # the one creation path (CLI and core)
+  if is_slot_wait(reason):
+    refuse "This hold is a slot wait. Docket shows slot waits itself: leave the ticket as waiting for a slot."
   ...existing checks
```

`is_slot_wait` matches whole words, case-insensitive:
- `build slot`, `slot wait`, `build limit`, `waiting for a slot`, `slots in use`;
- `N of M in use`;
- capacity states only: `at capacity`, `no capacity`, `over capacity`, `capacity reached`, `waiting for capacity`, `full capacity`.

A bare "capacity" passes, so "waiting on the capacity planning ticket" is fine. The coordinator narrowed it to that; the word list was left to the builder. Existing holds are untouched and still load.

## Evidence

- **Unit tests:**
  - 14 refusals, including `waiting for a build slot (8 of 8 in use)`;
  - near-misses that still pass: `Slot machine design`, `Waiting on the 2 of 3 checks in CI`, `Capacity planning review`, `see docket capacity`.
- **Store tests:** every wait kind refuses a slot-wait reason and leaves no hold file:
  - a ticket, rescope, an instruction, a condition with a recheck, the owner, a pull request URL, or a question or step ID.

  Real dependency holds still work, and an old slot-wait hold file still loads.
- **CLI probe:** the 8-of-8 reason exits 2 with the refusal; "Revisit scope with owner" succeeds.
- **Gate:** `scripts/gate.sh` exit 0 at a180cd90 after merging the work branch at 793ad202 (round 3: the only conflict was the ticket file's stage line; product code merged cleanly).

## Merge Danger

**Door:** two-way

**Blast Radius:** hold creation

**Merge order:** the docket coordinator holds picture rounds with "waiting for a build slot" reasons. That's the stopgap until docket shows a design round's slot wait itself (nwi.11, nwi.13). After this merges, those holds can't be created. Picture rounds waiting for a slot will then show as needing design until nwi.11 and nwi.13 land. Merging this after them avoids that gap.

"at capacity" matches on word prefixes, so "at capacity planning review" is also refused.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
