# Review: docket-nwi.51 (gate time)

Coordinator t5cg, 2026-12-22. Report `report.md`, head `394651c73048284a9721ca2a7157dd610f519795`.

Accepted with the target missed: 22% for the admitted gate, against the 30% target the builder set itself. Measured honestly, with the same 2,087 tests in every run. The change is small: test-profile optimization of seven dependencies, plus the owner-approved timing lines. A planted failure still stops the gate. The fix-round preflight and the keeping of timing lines from passing gates are skills changes, routed to t5c8. The ETXTBSY race is filed as docket-1xt.

## Fix round

Coordinator t5cg, 2026-12-23. `report-r2.md`, head `5b3af4af37b36358468140e3a5f642986f6340b7`. Accepted: the test now requires both the slot line and the total line, exactly once each and in order; no production code changed.

## Fix round

Coordinator t5cg, 2026-12-23. `FIFO`, head `admission`. Accepted: the merge keeps mains
## Fix round

Coordinator t5cg, 2026-12-23. `protocol`, head `and`. Accepted: the merge keeps mains
## Fix round

Coordinator t5cg, 2026-12-23. `nwi.51s total-time line; all 15 gate-slot tests pass.\n`, head `report-r3.md`. Accepted: the merge keeps mains
## Fix round

Coordinator t5cg, 2026-12-23. `3902396ab7797e08e51906643265944128daf657`, head ``. Accepted: the merge keeps mains