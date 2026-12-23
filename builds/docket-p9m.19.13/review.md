# Review: docket-p9m.19.13 (collision-held builds visible)

Coordinator t5cg, 2026-12-22. Report: `report.md`, head `16dff9bd5c9264bca3664e2cafd837e062e1b112`.

Accepted. Implemented per my revised decision: waiting_for_slot plus an additive held_by, contract v1, no protected files. All three verdicts are tested; an ordinary wait is unchanged; a replay hazard was found and fixed; both gates pass. The held_by contract is noted for docket-nwi.47.
