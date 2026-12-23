# Review: docket-nwi.33 (a lapsed grant can still launch)

Coordinator t5cg, 2026-12-22. Report: `builds/docket-nwi.33/report.md`, head `92e62ae526d39fc6256044118232f1fa4a77934f`.

Accepted.
- **The fix:** `docket slot redeem` consumes the exact live grant under the machine lock in every project, not only collision-enforced ones. An expired, held or replaced grant cannot authorize a launch. Both modes use the existing `Granted -> Launching` transition, and the slot stays reserved until a matching Herdr turn or `launch-failed`.
- **Tests:**
  - The regression failed first: a plain project opened a terminal on no redemption and went over the total.
  - 65 slot tests pass, including the cross-process replay through the real journal and lock.
  - verify-collisions passes all 12 tests.
  - The gate passed at the merged head.
- **Follow-ups (not in this PR):**
  - Dispatch must call `slot redeem` before every launch in every ranked project. The report's "Remaining work" goes to the skills coordinator.
  - The fields dispatch will then read (`granted[].id`, `launching[].id`, and the `slot redeem` reply `state`, `launch.ticket`, `launch.job`, `launch.id`, `launch.admission.tip`) join the contract in docket-nwi.47.
  - The `wip/docket-nwi.15-slot-model` known gap 1 should flip once redemption is modelled; noted on docket-nwi.15.
- **Downgrade:** older binaries cannot reconcile a pending plain redemption, so drain launches before downgrading.

Publish with the collision check and then the gate.
