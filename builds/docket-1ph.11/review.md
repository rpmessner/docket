# Review: docket-1ph.11 (hide unavailable issue chat)

Coordinator t5cg, 2026-12-22. Report: `builds/docket-1ph.11/report-r2.md`, head `fb113c28678c6797f01659f24104ad9dfa4a717c`.

Accepted. Matches "Hide chat, notice at top" (I compared the notice with the picked mockup: identical apart from a full stop). Reads launcher.json once; additive v1 keys executable and issue_chat; the CLI reader is shared and the guard reader is unchanged; the PATH and permission check is in docket-platform, with boundary.rs unchanged. Red then green tests, and the gate passes. Note for the owner: until Skills declares issue_chat, chat is hidden everywhere (in pr.md Merge Danger). Skills handoff: sk-xr6.73 / docket-nwi.47.

The merge resolved a consumer_contract.rs conflict as I directed: main's daily-warning structure, with the launcher read moved into warning(). Every test from both parents is kept, and 6 contract tests, the same-day unit test, clippy and fmt pass.

## Recapture round

Coordinator t5cg, 2026-12-23. `report-r3.md`, head `c14cfbe4cc515e948df58979869fe902ab12bd1b`. Accepted: main merged cleanly, and the new pictures differ from the accepted ones only where the report explains.
