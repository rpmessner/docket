# Review: docket-nwi.37 (a stopped first build rejoins the line)

Coordinator t5cg, 2026-12-22. Report: `builds/docket-nwi.37/report.md`, head `b8e520decedf72474767e748f16d1d8e0c04f673`.

Accepted.
- **The fix:**
  - The lifecycle table now allows `Stopped + BecomesStartable => Waiting` and drops the `NeedsAsk` refusal. The matrix and diagram are updated with it.
  - The reader rejoins a stopped `new` or `design_round` job only when the ticket is startable, its terminal is gone and its report count is known to be 0.
  - Finishing jobs and `--self` still need an explicit ask.
- **Capacity JSON:** `docket capacity --json` gains `excluded.unclaimed` and counts `excluded.waiting_for_slot` only for ranked waits. The field is additive. Dispatch does not read `excluded`, so it stays out of docket-nwi.47.
- **Tests:** the red fixtures failed first, and 66 slot, 33 stalled and 28 unit tests pass. verify-slots ran against an overlay of the archived model (893,872 states, all assertions after the count update), and verify-collisions passed all 8 before the merge. The gate passed at the merged head.
- **Known limit:** any earlier numbered report suppresses the automatic retry, even when this attempt never reported. The report names this as a follow-up, not a done criterion.

Publish with the collision check and then the gate.
