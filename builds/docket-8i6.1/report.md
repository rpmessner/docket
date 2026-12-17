# docket-8i6.1 — scoped coordinators and queues

Branch `feat/docket-8i6.1-scoped-coordinators`, clean worktree. No push, PR, ticket changes or scratch terminals.

- `04185d0c206e11401afb77bd24cadafb6d7ed191` matches live candidates, conflicts and ended history by checkout and scope. Missing scope means repo. Empty and null labels never grant repo authority.
- `c1c9ad14ed702aaca55eefd0fe15a19d2215a894` adds `--scope <top-level epic ID>|repo` to `ready --go` and `stalled`. Filtering follows shared slot and blocker accounting. It covers board availability, stops, stale holds, reports, design waits, hidden marks and finished epics.

For the next build: `Repository::initiative(id)` returns the top-level epic ID (including itself) or None. `Config::initiatives(main_checkout, &snapshot)` gives labelled routes keyed by scope; use `Route::own_address()` for a reachable, unique owner. `Config::link_for(root, Some(epic_id), &snapshot_result)` gives the configured link including recovery; None selects repo. Resolve ticket ancestry before lookup. No new persisted state or notice routing.

## Evidence

Before implementation the fake-hc CLI tests returned scoped t5 instead of repo t1 and rejected `--scope` as unknown. Captured unscoped stdout from the base in `crates/docket-cli/tests/fixtures/unscoped-{ready,stalled}.json`; only generated Go timestamps are normalized. Final CLI rerun: coordinator 3 passed, stalled 16 passed, 0 failed. The scoped fixture checks one live listing per invocation, two live initiatives, nested ancestry, uncovered and unparented work, and repo rows still waiting for slots consumed by other scopes. Duplicate A returns A to repo without returning B. Core tests also check separate recovery for exits 129, 143 and 0.

`docket check` in the main checkout: valid, no errors; existing unpublished-record and idle-claim warnings. `git diff --check 8cc5b271ede83050559e3d2d737efe80f75e5e5e...HEAD` clean.

## Review notes

- Standards: initial Clippy findings (untyped JSON, discarded error, fixture writes and function length) fixed before the green gate. Existing link FSM unchanged. No open blocking findings.
- Spec: reviewed decisions 1, 2, 9 and 12 and both builder checks against the pinned diff. Scope is not a new capacity pool. Conflicts are observable through core links, not a new window or coordinator JSON layout. No missing ticket work found.
- Risk: the shared lookup could misidentify an initiative as repo or recover the wrong ended session. The fake-hc identity and byte comparison tests and the core recovery test passed. If Herdr cannot be read, existing offline warnings apply and no live initiative coverage is inferred. The CLI filter is not a launch reservation. No real coordinator launches, desktop trial or delivery tested; launch, notice routing and UI belong to later tickets.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited 0. No compiler warnings. The question fixture emitted its missing evidence/recommendation warnings.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
test tests::platform_names_stay_in_platform ... ok
text guard ok (992 tests, 0 expectations)
Ran 10 tests in 0.296s
OK
Ran 13 tests in 0.003s
OK
```
