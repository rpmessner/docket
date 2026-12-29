# Review: docket-nwi.62

Coordinator t805, 2026-12-25. `report.md`, head `f7a4d840`. Accepted.

- Cause matches the live incident: each pickup path turned a failed pull request read into an empty listing, so docket-ism at merge-approval fell through to `unclaimed`.
- Fix is one rule in three places: `Facts.pulls_unknown` (set from `reviews.is_none()`), `Evidence.pulls_unknown` (from `pull_index` failing) and `Feed::read_failed` (listing cache has an error), each combined with `pickup::pull_by_stage`. `remote.rs` passes false because its pulls are a known list.
- A working read is unchanged: an empty listing at merge-approval still reads `unclaimed` (tested).
- No new pickup value; the contract is unchanged. No extra GitHub requests.
- Accepted gap: later stages (integrate, close-out) keep today's reading on a failed read; the brief scoped merge-approval only.
- Gates: gate.sh ok at f7a4d840. Publish reruns it.
