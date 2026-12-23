## Summary

Tickets: docket-nwi.47
Design: None: nothing a user sees changes.

`docket contract --json` now lists every capacity, redemption and stalled-board field the dispatch launcher actually reads. The contract stays at version 1, because the owner picked **Additive within v1** on docket-q-659d19e4b869019b. Adding optional launcher fields keeps v1. Removing or changing a field in the frozen v1 snapshot still fails the check.

```diff
 consumer contract v1 (frozen snapshot)
   launcher_fields: ready --go, slot ask, capacity, …
+  capacity: launching[], waiting[]; granted[].admission {id, target, tip}
+  slot redeem / redeem --self: launch, state, ticket, admission {id, target, tip}
+  stalled: board, finished_epics[], needs_attention[], stale_holds[], tickets[].accounted, unreported[], …
 snapshot test
-  current contract must equal the frozen v1 shape
+  frozen v1 shape must be a subset of the current contract (additions pass, removals and changes fail)
```

The README states the rule and cites the owner's answer. CLI output, pickup values, the guard-hook consumer, installer scripts and Skills files are unchanged. Fields whose producers haven't merged yet (nwi.34, nwi.44, nwi.46, 1ph.11, p9m.19.13) are left out on purpose; the report lists them to add once they land and dispatch reads them.

## Evidence

- **Before:** `capacity_and_slot_ask_keep_the_fields_dispatch_reads` failed with `launcher contract does not list capacity.waiting[]`.
  **After:** it passes. All 111 tests in the CLI contract, slots and stalled suites pass.
- **The snapshot rule:** both snapshot tests pass. One deletes `capacity.running` from the frozen v1 shape and checks that the change is rejected.
- **A real CLI row:** a wait test deletes `job` from a row the real CLI returned and gets `capacity.waiting[] no longer reports job`.
- **Against Skills:** the built `docket contract --json` reports version 1 and lists every omission named in sk-xr6.73's partial report.
- **Not verified here:** the Skills-side declaration check (sk-xr6.73) resumes after this is merged and installed.
- **Gate:** `scripts/gate.sh` passes at b590a073.

## Merge Danger

**Door:** two-way

**Blast Radius:** consumer-contract

The install minimum and all non-launcher metadata match the frozen v1 snapshot exactly. No command's output changed.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
