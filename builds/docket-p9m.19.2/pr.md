## Summary

Tickets: docket-p9m.19.2
Design: None: nothing a user sees changes.

Second slice of "Don't run builds that edit the same files side by side" (docket-p9m.19): with enforcement switched on for a project, a build that would edit the same files as work in flight waits without using a slot, and the next build that doesn't overlap takes the slot. Enforcement is off everywhere until Dispatch uses it and the pilot week is reviewed.

```text
rank pass (both passes), enforcement on for the ticket's prefix
  candidate overlaps a claim, or its footprint is unknown -> skip, no capacity spent
  otherwise grant -> reserve its exact paths (wait journal, under the slot lock)
grant
  redeem once -> launching -> started
  scope / target / overlap / roster changes before redeem -> revoked, no lapse
  uncertain launch  -> keeps slot and claim
  proved no start   -> releases only the unused reservation
stopped build -> frees its slot, keeps unpublished paths until PR handoff
docket capacity -> names blockers and their paths
collision_enforce = []   (machine-local list of ticket prefixes; empty by default)
```

## Evidence

- **Before:** with two concurrent readers, two overlapping jobs both got slots; an enforced grant had no redemption identity.
- **After:** 52 slot, 24 history, 3 lifecycle, 4 collision, 17 rank and 2 replay tests pass. Real CLI processes race on temporary Git repositories and a shared lock: one overlapping claim and one redemption win, and a disjoint job takes the other slot. With enforcement off, p9m.19.1's fixture still grants the same tickets in the same order as before. Merge verdict tests are unchanged.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at 4a4d1cb6 on base 40833877.
- **Not verified:** live Herdr and GitHub launch and recovery. Dispatch's side (`docket slot redeem`, `docket slot launch-failed`) is a proposal for skills, not part of this change.

## Merge Danger

**Door:** two-way

**Blast Radius:** slot-lifecycle

Off by default, and no live setting changed. Enforcing grants write new wait-journal events, so every reader must be on this version before anyone switches enforcement on.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
