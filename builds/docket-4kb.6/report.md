# docket-4kb.6 — Graph epic counter

Committed f9f9bc781e9024a2de9543e8ab10c485cbf3ab6e on feat/docket-4kb.6-graph-epic-counter. Clean worktree. No push, PR, ticket close or scratch terminals.

The counter was wrong. It used the index and length of all diagrams. Decision 41 defines map categories, and the owner's docket-clt explicitly confines arrows to the focused category in map order, even on All. `Overview::group_items` now supplies the tiles, arrow destinations and availability, and both counter numbers. A focused epic outside the saved filter stands alone. No wording, layout, or category changes.

## Evidence

- Red: `cargo test -p docket-window --locked graph_arrows_count_only_reachable_epics` exited 101 before the fix. Six pages (including parked, cross-blocked and finished work); repeated forward clicks reached only test-1 and test-5, then the rendered `Epic 2/2` assertion failed.
- Green: `cargo test -p docket-window --locked graph_arrows` passed 3/3. The new headless test checks `Epic 1/2`, `Epic 2/2` and exactly those two Active tiles. Also checked singleton `Epic 1/1`, category ends, and navigation after finishing a child.
- `docket check` in main: valid, no errors; unrelated warning `docket-4bo.13: claimed, nothing running`. `git diff --check` clean.

## Review against e8a700d4fa678c1c11b7b86f750b441e4fdb7342

- Standards: no open findings. Reused the existing fixture writer for finishing a child instead of disallowed fs::write. No new state or lint exceptions.
- Spec: no findings. Preserves docket-clt, including both keyboard and button boundaries. All still shows all categories; Active shows the two counted in the fixture.
- Risk: no findings. Board shares grouping; the separate unassigned tile is still excluded from epic groups. `board_finished_and_unassigned`, `board_map`, `epic_map`, and `arrows_walk_each_map_group_in_both_directions_without_wrapping` all passed. No persistence, wire, public API, config or concurrency changes.

## Final gate

`CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=2 nice -n 19 scripts/gate.sh` exited 0. Window: 462 passed, 0 failed. CLI sample fixture emitted missing evidence/recommendation warnings. Final output:

```
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (812 tests, 0 expectations)
Ran 10 tests in 0.257s
OK
```

## Not verified

The original six-page snapshot was not available. Main's `docket graph --json` changed from seven to eight pages during the build; four had only closed children (docket-dnc, docket-dnc.37, docket-dnc.30, docket-akf). Category membership, not the epic's own open status, separates reachable pages. I did not inspect the owner's live window. No remaining implementation work; publication and close-out are with the coordinator.
