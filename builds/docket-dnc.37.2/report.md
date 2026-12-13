# docket-dnc.37.2 — Board filters and ticket List

Branch `feat/docket-dnc.37.2-board-filters-list`, clean, not pushed. Both commit hooks passed.

- `ff0e8051556d965d5fbc5463f99772bce3fa81c7` — share Board status and add a count-only search event.
- `76be9fdf5918559123274f12ef3552d1315f3509` — Board modes, List navigation, virtual rows, search, drawer and tests.

## Owner walk still pending

From the worktree run `target/debug/docket ui`. Board starts with three columns and the hidden Done count. Try Blocked only, then All work. Show Done and follow a `+N more · View all M` link. List should show M rows with removable epic and Done chips. Press `/`, type words from an old closed ticket, press Enter to open the first result. Close the drawer, press Escape to clear the query, then Clear filters for every status. Return to Board: Done should still be shown.

## Verification

`scripts/gate.sh` exited 0, including 106 window tests. `cargo build -p docket-cli --locked`, `docket check`, `git diff --check 5dd4c101...HEAD` passed. Filter tests initially failed to compile before implementation. Updated rendered pointer tests for the changed tab/card positions. New GPUI tests click the Done toggle and cap, reload with reordered repos, reach all six closed children, search, and open a row by click or Enter. The journal test reads back a zero-result search without the typed string. Unit tests cover mode restoration, empty copy, case-insensitive all-word matching, sorts, no-project grouping and the last of 2,000 rows. No 2,000-ticket frame benchmark.

Gate tail:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (223 tests, 0 expectations)
Ran 10 tests in 0.254s
OK
```

## Evidence and critique

`evidence/board-before.png` and `board-after-live.png`: native scratch windows, made-up Harbor repo, workspace 15 silent, PIDs 3611508 and 3669029. Both closed. Final Hyprland check: only PID 3644058, runtime `/run/user/1000`, not the scratch runtime `/tmp/dnc372/run`. No owner window driven.

GPUI headless captures via the window's shot renderer with the same fixture: `board-after.png`, `board-done-shown.png`, `board-blocked-only.png`, `list.png`, `list-from-more.png`, `list-search.png`, `list-empty.png`, `board-narrow.png`, `list-narrow.png`. Narrow is 780 vs 1198 logical pixels. Live build membership can differ from the fixture's in-progress fallback.

Affordance review: minor clickability issue (row hit areas ended at different positions) fixed with full-width rows and aligned status, priority and dates. Minor state-visibility issue (stacked chip labels) fixed with inline chips. Fixed singular result count. Action clarity and discoverability pass: underlined cap links, visible selected filters, keyboard hints and Clear filters even with zero results. No remaining capture findings.

## Standards

Reviewed `5dd4c101...HEAD` against AGENTS and the house baseline. No outstanding findings. Board mode and List navigation use exhaustive machines. Filters live in the window keyed by repo root, not in tickets; no view-preference file exists. No protected changes or suppressions.

## Spec

No outstanding implementation findings. Last change uses the latest available commit, note or close date, falling back to creation. The List reuses Timeline's history read before closed tickets are removed. Interactive scope only: no split pane, grouping, picker or new CLI navigation command. Declined to judge owner preference; the owner's walk remains for sign-off. Ready for coordinator review.
