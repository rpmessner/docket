## Summary

Tickets: docket-nwi.33
Design: None: nothing a user sees changes.

A grant that ran out, was held or was replaced can no longer authorize a launch in any project. Before, only collision-enforced projects checked the grant at launch. Elsewhere a launch with a stale grant opened a terminal and went over the slot total.

```diff
 docket slot redeem TICKET JOB GRANT_ID
-  collision-enforced projects: consume admission.id
-  other projects: no check; the launcher opens the terminal anyway
+  every project, under the machine lock:
+    the exact live grant -> Granted => Launching; reply state=launching, launch {ticket, job, id[, admission]}
+    expired, held or replaced -> refused
   slot stays reserved until a matching Herdr turn, or slot launch-failed
 docket capacity --json
+  granted[].id, launching[].id   # additive; enforced admission payloads unchanged
```

## Evidence

- **Before:** the plain-project regression opened the terminal with no redemption. `docket capacity` then showed one running build marked ungranted plus a second live grant under a total of one.
- **After:** a stale grant is refused at redemption in both modes. All 65 slot command tests pass. The new cases cover a held grant, an expired enforced grant, and replaying a plain redeemed slot through cancellation and a matching labelled start. The replay test refuses a second redemption, and the old ID after a regrant.
- The collision check passes all 12 tests on the merged head.
- **Not verified:** dispatch calling `slot redeem` for plain projects (a skills change to follow). Until it does, the launcher still bypasses grants that have no admission.

## Merge Danger

**Door:** one-way

**Blast Radius:** slot-grants

An older docket cannot reconcile a pending plain redemption: let pending launches finish before downgrading. New fields are additive.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
