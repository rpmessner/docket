# Review: docket-nwi.46 (owner stops free build slots)

Coordinator t5cg, 2026-12-22. Report: `builds/docket-nwi.46/report.md`, head `97a1e848e962f484a55647a2a0fc9cf5331e9f66`.

Accepted. Frees the slot only once the terminal is idle, done or gone; working, unknown and unresolved launches still count, and path claims are kept. Requeues as resume at the original Go time, under the same limit. The lifecycle table, matrix and Mermaid agree. Red then green tests, and both gates pass (collisions and workspace). Additive capacity JSON `paused` noted for docket-nwi.47. Shares slots/reading.rs with nwi.33 and nwi.37 (queued ahead): expect to resolve at publish.

## Round 2 (merge main)

Coordinator t5cg, 2026-12-22. `report-r2.md`, head `3ce2622aea81919d2e572f7cf31bee88f940614e`. Accepted. Main's held_by, attempts and records fixtures are kept. A replacement for a retired paused build now ranks as new (red then green). 97 slots and 33 stalled tests, the lifecycle matrix, verify-collisions and the gate all pass. Told p9m.19.17, which works on the same ranking.

## Round 3

Coordinator t5cg, 2026-12-23. `report-r3.md`, head `ecf568df`. Accepted: the owner stop frees a slot, OwnerPaused leaves the lapse counts alone (red then green), and the paused list is boxed for the window enum size; 104 slot tests and the collision verifier pass. The gate failed only on main's two tests, fixed since by #563. #560 changed the same slot-reading code, so a merge round follows.

## Fix round

Coordinator t5cg, 2026-12-23. `report-r4.md`, head `78818efc6e3276e42f6cd59a94aad5bd0ceae162`. Accepted: main merged keeping both sides (the nwi.45 waiting-kind refresh and the owner stop); 107 slot tests and both gates pass.
