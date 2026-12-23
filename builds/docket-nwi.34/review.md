# Review: docket-nwi.34 design round

Coordinator t5cg, 2026-12-21. Report: `builds/docket-nwi.34/report.md`.

Accepted as a design round: the pictures were published to pr-assets and filed as docket-q-fe5dd675cfe2c5a1. The owner picked **Ticket and project**.

Next:
1. Retire the round.
2. Build the picked option when the ticket gets a slot.

The merge resolved six slot-code conflicts as I directed (report-r4 table): main's replay, attempts, collision waits, held_by, admission pin and records footprint are kept, and the lapse diagnostics are added on top. Lapse tests fail on main alone and pass on the merge. 91 slots and 33 stalled tests, the collision and lifecycle tests, verify-collisions (14), clippy with warnings denied and fmt all pass.

## Recapture round

Coordinator t5cg, 2026-12-23. `report-r4.md`, head `0836db159140df123a096d70c60f89d0afcfa77d`. Accepted: main merged cleanly, and the new pictures differ from the accepted ones only where the report explains.
