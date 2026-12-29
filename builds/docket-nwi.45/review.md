# Review: docket-nwi.45 (waiting design round becomes after_pick)

Coordinator t5cg, 2026-12-22. Report: `builds/docket-nwi.45/report.md`, head `7042ea8cef0077b18826270193cef012c90718d6`.

Accepted. Refreshes only an existing design_round wait to after_pick, before ranking, and journals it once. Active grants and running turns keep their kind; a stopped design still needs an explicit ask; a direct pick with no earlier job joins as new (my answer). The CLI regression failed first; 70 slot tests, the collision check and the gate pass. slots.rs was added to scope with my approval. No protected files.

## Round 2 (merge main)

Coordinator t5cg, 2026-12-22. `report-r2.md`, head `09d480a89a7a7c67e3faaf02fe3b27c127a826f6`. Accepted. Main's attempts, held_by and stopped-job retry are kept. A new guard stops a closed design round from requeueing on its own, and the test fails with the guard removed. 92 slots and 33 stalled tests, verify-collisions and the gate all pass.

## Fix round

Coordinator t5cg, 2026-12-23. `focused`, head `tests`. Accepted: conflicts with main resolved keeping both sides; the tickets
## Fix round

Coordinator t5cg, 2026-12-23. `pass,`, head `and`. Accepted: conflicts with main resolved keeping both sides; the tickets
## Fix round

Coordinator t5cg, 2026-12-23. `the`, head `gate`. Accepted: conflicts with main resolved keeping both sides; the tickets
## Fix round

Coordinator t5cg, 2026-12-23. `failed`, head `only`. Accepted: conflicts with main resolved keeping both sides; the tickets
## Fix round

Coordinator t5cg, 2026-12-23. `on`, head `mains two since-fixed tests.\n`. Accepted: conflicts with main resolved keeping both sides; the tickets
## Fix round

Coordinator t5cg, 2026-12-23. `report-r3.md`, head `c2b7c14a03ce9cb01cc72747680d53a2bae05c15`. Accepted: conflicts with main resolved keeping both sides; the tickets