## Summary

`docket capacity` run inside a linked worktree could let that worktree's ticket files stand in for the project's main checkout in the machine-wide slot reading. A ticket closed in main, but still open in the worktree's copy under its epic's Go, could then get a slot. That's what sent six stray "Slot granted" notices for closed skills tickets on 2026-12-30. Slot readings now always use the configured main checkout, including its uncommitted closes. If main can't be read, the reader doesn't fall back to the worktree's copy.

```diff
 Machine::load_with(reader checkout)
-  reader is a linked worktree of project P → use the worktree's tickets as P
+  always read P from its configured main checkout (working tree)
+  main unreadable → P is unknown, never the worktree copy
```

The window wasn't involved: it reads each project from its configured root. The swap predates #705, so the ticket's title, which blames the window after #705, is wrong. `capacity.rs` moves the unchanged no-limit path into its own function to stay under the length lint.

Tickets: docket-uba.6

## Evidence

- New test `a_slot_read_in_a_worktree_does_not_grant_a_ticket_closed_in_main`:
  - On main faad4385 it **failed**: main granted nothing, but the worktree reader returned a `new` grant with `free: 0`.
  - It **passes** on this branch: one free slot, no grant and no history entry for the closed ticket.
- All 128 `--test slots` cases pass.
- `verify-slots.sh` passes (6 capacity model tests and 4 lock tests).
- `verify-collisions.sh` passes (15 tests).
- `scripts/gate.sh` passes in full with an empty private data folder at 5cdbcf5f.
- `docket check` and `git diff --check` pass.

Nothing to try in the window: this changes only what a command run inside a worktree reads.

## Merge Danger

**Door:** two-way.

**Blast Radius:** small. Slot readings started from a linked worktree. Readings from a main checkout and from the window are unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
