# Review: docket-nwi.36 (questions keep a design round in line)

Coordinator t5cg, 2026-12-22. Report: `report.md`, head `d42f403fbcd7291fd400a62233cb5c225d82ab60`.

Accepted. Uses the existing design_wait mapping; choice and confirm keep the place, a pending pick removes and explains, and withdrawal restores. Red then green on real CLI commands; the gate passes. Two files, no contract change.

## Coordinator fix after main merge

Coordinator t5cg, 2026-12-23. Resolved the output.rs conflict by keeping both status lines (design-pending and collision). After main's merge gave Waiting PartialEq, clippy's assert_is_empty flagged one test line, and I changed it to assert_eq against an empty Vec (head 89b4f15d). Slots (92), stalled (33) and questions (49) pass, and clippy is clean.
