# Review: docket-nwi.50 (gate admission over an inherited fd)

Coordinator t5cg, 2026-12-23. `report.md`, head `46967545bb457cd8306bc5b985848f72d7fa5e48`. Accepted. The wire shape matches the ticket. Tests over real child processes went red then green, the fd-leak mutation is caught, the run without the variable is byte-identical, and a closed reader keeps human output. 15 tests and the gate pass.
