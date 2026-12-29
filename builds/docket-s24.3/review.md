# Review: docket-s24.3

Coordinator t805, 2026-12-25. Rounds 1 and 2; head `f5b925b9`. Accepted.

- Round 1: the list no longer asks for `statusCheckRollup` and `files`; a per-PR `pr view` fetches them only for a new head or pending checks. Finding sent back: an empty check list counted as unfinished, so in projects without CI (all of the owner's) every read became 1 list + N views, costlier than today.
- Round 2 fix: an empty list on two consecutive reads of the same head settles as "no CI"; then only the cheap list. A head change restarts the count; pending checks still refetch. Accepted limit: CI that first appears after a head settles empty shows at the next push.
- Cached files stay correct: files only change with the head, and a head change refetches.
- Tests: 8 in `pulls/tests/cheap_list.rs`, including late CI and head change after settling.
- Point cost not measured from the build shell; request counts stated.
- Gates: gate.sh ok at f5b925b9. Publish reruns it.
