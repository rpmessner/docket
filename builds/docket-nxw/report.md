# docket-nxw — ready for coordinator verification

Commit `4891f6e546c1cb2ff9daa912639f5a053367d9af` on `fix/docket-nxw-one-filter-control`. Merging `origin/feat/docket-dnc.37.3-split-desk` reported already up to date. No push, PR or ticket closure. Pre-existing untracked `tickets/docket-nxw.md` untouched.

## What the captures showed

The critique was partly stale. Board already uses `Theme::filter` in `board.rs`, as do List and the Board/Graph epic map. Timeline has a legend, Backlog has actions; neither has a filter. Only Answered imitated the underlined tabs. In the fresh grouped views the project names started at 8 logical px on Backlog, 20 on Timeline and 24 on Board/List/Graph, not 16 vs 32. The PNGs render at 2×.

All six now use a **16 logical px** pane gutter for headers and rows. Card interiors and chart geometry remain separate. Answered uses the existing outlined pill (Jakob’s law: retain the familiar filter convention), with 4 px gaps to group it separately from search and navigation (proximity). Proposed and implemented labels: **No merges**, **Multiple choice** (single or multi), **Approvals**, **Written answers**, **Merge approvals**, **All**. The active pill shows the filtered count; the tab retains the total. The optional row kind uses the same words. No changes to selection rules or shortcuts. Updated `docs/specs/docket.md`.

## Try it

From `/home/rpmessner/dev/utils/docket-onefilter`, open `target/nxw/compare-658.png` and `target/nxw/compare-1198.png` (before left, after right). All 24 full captures are in `target/nxw/{before,after}/`, named by logical width and view. Preserve them before retiring the worktree. To regenerate after captures and exercise clicks:

```sh
shots=$(mktemp -d)
nice -n 19 env DOCKET_PICKER_SHOTS="$shots" CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 cargo test -p docket-window --locked --lib -- grouped_finders filter_clicks filters_and_search board_filters
printf '%s\n' "$shots"
```

After coordinator installation, choose All projects and change ticket tabs. Project names should stay on the same vertical line. Open Decisions → Answered with answers present. The six pills fit one line at 658 and wrap to two in the split pane at 1198. Click Merge approvals, then All; try `/` and Escape. Check that only the selected tab has the navigation underline and the pill count follows matches.

Native GPUI offscreen tests seed temporary made-up repos; no browser preview, unit, URL, database, walkthrough, video, live window or scratch terminal. No owner window driven or captured.

## Standards

Reviewed `git diff a2617f64d81a3049d6184ea45f22a4620e24ce97...HEAD`. No findings. Reused the existing control and capture helper; no new state machine, exceptions or protected changes.

## Spec

No open findings. Red before implementation: missing Multiple choice and Timeline at 12 px instead of 16 for the section bounds. Green after: five focused tests, including real clicks at both widths, section positions on five ticket views, and search/history. Captures inspected at both widths. No new controls invented for views without filters. Unrelated colours, project badges and Board chrome left to sibling tickets.

## Risk

No persistence, wire, public API, shared config or concurrency changes. Existing answer inclusion and click handlers retained. The rendered tests compare returned answer IDs, check map filter state, exercise Board and List controls and preserve search/history. Grouped Board with no blocked tickets shows All work rather than the single-project Clear filters empty state; tested Clear filters on a single project. No unresolved implementation work.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 scripts/gate.sh` exited **0**. Full output: `target/nxw/gate.log`. CLI fixture printed missing evidence/recommendation warnings; test passed. Main checkout `docket check`: valid, no errors, unrelated claimed-ticket warnings.

```text
test result: ok. 308 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 29.95s
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
text guard ok (513 tests, 0 expectations)
Ran 10 tests in 0.361s
OK
```
