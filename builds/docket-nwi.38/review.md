# Review: docket-nwi.38 (gates wait in arrival order)

Coordinator t5cg, 2026-12-22. Report: `report.md`, head `7e6188d93147a9460d86622c3eaebab5ee517c51`.

Accepted. FIFO admission under a mutex, with per-waiter OS locks, so a SIGKILLed waiter drops out. 12 subprocess tests; red then green. Protected: scripts/gate_slot.py and its test only; this is the ticket itself, and the PR says so, so the owner approves the protected change by approving the PR. The dispatch timeout follow-up goes to the skills coordinator.
