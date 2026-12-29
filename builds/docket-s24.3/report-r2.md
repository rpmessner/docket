# docket-s24.3 report, round 2

Head: f5b925b9 on feat/docket-s24.3-cheap-list. Not pushed. Round 1 is in `report.md`.

## What changed
An empty check list no longer makes a pull request refetch forever (`pulls/forge/details.rs`).

Settle rule: a pull request whose check list is empty or null on **two consecutive reads of the same head** is treated as having no CI. From then on it costs only the cheap list. I chose a read count over a clock because it needs no time source and is deterministic to test. At the usual cadence it is about one extra read, so one `pr view` the first time and one confirming it, then nothing. The count is `EMPTY_SETTLES_AFTER` and is kept per (checkout, pull URL).

What still refetches:
- A head change (the count restarts).
- Non-empty checks that are not all finished, as before.

Known limit: checks that first appear after a head has settled as empty are only noticed on the next head change. That is the cost of the rule the brief asked for. A push that starts CI changes the head, so in practice it is covered.

## GraphQL requests per read, repo with N open pull requests and no CI
- Before this ticket: 1 list, a single `pr list` with `statusCheckRollup` and `files`. (gh pages that query at 100 per page, so `ceil(N/100)` requests, 1 for N ≤ 100.)
- Round 1 as built: 1 list + N views on every read, always, because empty counted as unfinished.
- Now: the first read is 1 list + N views, the second read is 1 list + N views, and every read after that is 1 list. For N ≤ 100 that is 1 request, the same count as before but with far smaller pages (no nested checks or files). The list is still `ceil(N/100)` requests at large N.

GraphQL point cost was not measured (no gh sign-in on this machine). The numbers above are request counts.

## Tests (`pulls/tests/cheap_list.rs`, all pass; `pulls::` 78 passed)
- `no_checks_are_refetched_until_empty_twice_then_only_the_cheap_list`
- `ci_that_registers_late_still_updates` (empty, then pending, then finished)
- `head_change_after_settling_refetches`
- The five round-1 tests still pass.

## Gate
`cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-s24.3 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`: exit 0 at HEAD f5b925b9. It is the only gate listed in the brief, so it is also the recorded gate list.

## Review notes
- Standards: clippy clean workspace-wide (`--tests`), `cargo fmt` applied, no untyped JSON.
- Spec: only the empty-list rule changed. Pending checks and head changes behave as in round 1.
- Risk: the stale-check window is the limit above. The cache is in memory and process-wide as before, with no persisted format.
- Unverified: real GitHub request counts and points.
