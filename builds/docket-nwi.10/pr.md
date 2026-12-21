## Summary

Tickets: docket-nwi.10
Design: None: nothing a user sees changes.

This adds machine settings for build slots (spec `docs/specs/build-slots.md`). `[builds] global` keeps its value and now means the **total**. A new `[builds] order` sets project order. `docket capacity` reports total, guaranteed and shared.

```text
docket capacity                         Builds: 8 in total · 3 guaranteed · 5 shared.
                                        (4 unparked on total 3: "Unparked projects (4) share 3 slots.")
docket capacity --json                  adds total, guaranteed, shared (null when unset); limit unchanged
docket capacity set N|--clear --owner   sets the total (same path as build-limit, which still works)
docket capacity order ROOT... --owner   project order, top first; --clear removes it
```

- `capacity::BuildSettings` reads the config: total, order, parked and caps. It converts into nwi.9's `slots::SlotSettings`, listing the projects in the order first, then any unlisted ones in `repos` order, each named by prefix.
- Shared is `total − unparked`, never below 0, and is never stored.
- No migration writes an order; only your first set does.
- Order writes keep comments and unrelated settings. A malformed order is refused on read and on write.

**Guard contract change, for your review:** `capacity set` and `capacity order` are owner-gated writes. The pinned owner-command list in `crates/docket-cli/tests/guard.rs` grows from 14 to 16. The matching dotfiles fallback list (`docket-owner.py` MINIMUM) has been sent to the dotfiles coordinator.

## Evidence

- `cargo test -p docket-core --lib capacity` passes 17 tests. They cover:
  - 8 total with 3 unparked gives 3 guaranteed and 5 shared; parking one gives 2 and 6; 4 unparked on 3 gives 0 shared;
  - unlisted projects come last;
  - a malformed order is refused;
  - an order write keeps comments;
  - the conversion into `slots::SlotSettings`.
- The CLI tests for guard, slots and the binary all pass.
- The full gate is recorded with closeout.

## Merge Danger

**Door:** two-way

**Blast Radius:** capacity output

The JSON output only gains fields. Nothing reads the new order or ranks with these settings until nwi.11. An unset total keeps today's "no limit configured" path, and nwi.11 is noted to keep that meaning.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
