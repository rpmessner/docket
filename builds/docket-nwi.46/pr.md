## Summary

Tickets: docket-nwi.46
Design: None: nothing a user sees changes.

When you stop a build, it stops using a build slot as soon as its terminal is idle, done or gone, so other approved work can start. Today the stopped build keeps its slot until it's released.

```diff
 slot read, a build held by an owner stop
-  counts as running until release
+  terminal idle | done | gone -> frees its slot; journal event owner_paused
+  terminal working | unknown  -> still counts
+  unresolved redeemed launch  -> still reserves
+  unpublished path claims     -> kept (overlapping work still waits)
 on release
+  back in the finishing queue as resume, at its original Go time
+  competes for grants under the same limit; listed in granted, not next
 docket capacity --json
+  paused: [ticket ids]   # optional; omitted when empty or unranked
```

Ordinary dependency holds don't change. `slots_paused` keeps its meaning, and the hold still links to its stop through `waits_on: instruction:<id>`.

## Evidence

- **Before:** stopping an idle build left `free: 0`, and the next ticket waited at place 1. Releasing two stops queued nothing.
- **After:**
  - The slot is freed, and both stops come back as `resume` in order.
  - A build stopped before slot history existed also requeues.
  - Covered:
    - a working or unknown terminal keeps its slot;
    - a dependency hold is unchanged;
    - a collision fixture where the paused build's unpublished edits still block the overlapping ticket while disjoint work is granted.
  - The lifecycle matrix and diagram tests agree.
- **Results:** the CLI suite passes (74) and the lifecycle suite passes (3). The collision check and the gate pass at the head.
- **Not verified:** stopping a real build; this used a scratch repo and fake Herdr.

## Merge Danger

**Door:** two-way

**Blast Radius:** build-slots

Older docket skips the new history event, so a paused build requeues automatically only with the updated reader. A hold set and lifted with no slot read in between leaves no pause line; `docket slot ask <ticket> resume` still covers that.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
