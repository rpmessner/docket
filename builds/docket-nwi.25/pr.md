## Summary

Tickets: docket-nwi.25
Design: none; nothing a user sees changes.

The build limit holds when a coordinator runs a fix round itself. A self-started round on a ticket whose pull request is already open keeps its slot until a newer report arrives or the coordinator releases it. Found by docket-nwi.15's check (build-slots decision 19).

```diff
 slot self T
+  record T's latest numbered report (under the history lock)
 capacity read, self-started finishing job
-  ticket in review (pull open)            -> done, slot freed
+  newer numbered report, or slot release  -> done, slot freed
+  otherwise (pull open, old report edited) -> still running
```

## Evidence

- **Before:** nwi.15's repro `a_self_fix_holds_its_slot_while_the_original_pull_is_open`, total 1. Apple's self round is still working, yet two concurrent capacity reads free its slot and grant Pear: `1+1>1`.
  **After:** both reads count Apple and withhold Pear's grant until Apple's `report-r2.md` appears. Editing the old `report.md` doesn't count.
- Mutation: reversing the report-round comparison makes the new-report assertion fail.
- 67 slot tests pass (CLI slots, core slot history, core slots), none ignored.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at 849bec86 on base fe67aacf.
- Nothing to try by hand: it shows only when a self round overlaps two capacity reads.

## Merge Danger

**Door:** two-way

The new history field is optional, so older history still reads.

**Blast Radius:** slots

Self fix rounds started before this change have no recorded report, so they free only on an explicit `slot release`. None are running now.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
