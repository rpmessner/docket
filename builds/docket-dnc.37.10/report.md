# docket-dnc.37.10 — Board epic map

Clean on `feat/docket-dnc.37.10-board-map`, base `c6b56b38869027e364d5f0f9734f8bdcc08b631d`. No push, PR, merge or ticket edits.

- `d9a489258193a4d13c592b7582c6869cf9c1eb66` Core summaries, lane counts, scoped Board and test
- `23b282f992b44ef5bc4720cc18810399e414532e` Shared overview, Board, controls and rendered tests
- `6da5ede3e59cc9870cb70baf21053f4ce4accb65` README, decision 46 and CLI help

## Try it

Run `target/debug/docket ui` in this worktree with a configured repo with at least three Graph pages. On Board, choose Cross-blocked, click a tile, toggle Blocked only, then switch to Graph and back. Expect the same epic. Escape returns to Cross-blocked. Click Board again to see All at the top. Focus a project with four or more completions, Show Done, then View all: List shows that project's closed tickets. Return to Board to see its focused row.

## Shared state

`crates/docket-window/src/overview.rs` now owns the single state-machine skeleton, filter, scroll handle, handles for keyboard focus, grid layout, full-tile targets and return button. `board.rs` and `graph/map.rs` render separate tile contents. The existing viewport parks the epic ID outside Graph so Board can use it without displacing the ticket reader. The Graph camera survives switching tabs. GPUI can clamp a position at the bottom of a shorter layout; the shared overview remembers the requested offset across that clamp. A rendered regression reproduced -160 becoming -132.5 and now verifies -160 on return.

| From | Open ID | Return | Filter |
| --- | --- | --- | --- |
| Map | Focus, fit | refuse | Map, rewind |
| Focus | Focus, fit | Map, keep position | Map, rewind |

Three Graph pages open the map. With one or two, Board opens all unfinished rows, including No project if present, and a finished-project summary. Graph opens the first unfinished page if available. Reselecting either tab opens All at the top. No project is a separate Board tile grouped by its own work, not counted toward the threshold. `@none` focuses it. Graph has no such page and returns to the map. Board totals follow Board membership; progress and groups follow Graph direct children, including parked children. Finished focus exposes Done cards and the existing cap/link.

Integration: `Summary::of` in `graph/summary.rs` takes children with their states, so Board does not load documents or compute diagram layout. Merge .37.9's blocker scan there and Graph tile additions in `impl Item for Diagram` in `graph/map.rs`. The tile shell is shared, the content is not.

## Evidence and critique

[20 wide](evidence/final-rail-1198.png) · [20 narrow](evidence/final-rail-658.png) · [2 wide](evidence/final-tram-1198.png) · [2 narrow](evidence/final-tram-658.png) · [Focus](evidence/final-focus-658.png). Matching `before-{rail,tram}-{1198,658}.png` and `final-focus-1198.png` in evidence. Made-up fixtures, workspace 15 silent, isolated XDG homes. Scratch windows closed. Only docket PID 3973969 remained, runtime `/run/user/1000`, not `/tmp/dnc3710/run`.

Information density: priority and progressive disclosure pass. The three active projects are visible before scrolling at both widths, cards only on focus. Scanning and cognitive load pass: two aligned pairs of labelled counts, selected filter outlined, finished rows compact. Finished tiles below the fold require scrolling. Fitts's law: the entire tile is clickable. Draft incorrectly grouped Night service as finished because three parked children were omitted. Fixed: the final map shows 3 active, 1 cross-blocked, 1 idle and 15 finished. No overlap seen.

## Review and checks

- Standards against base: `git diff c6b56b3...HEAD --check` clean, protected files unchanged, no new dependencies or exceptions. `docket check` valid; existing stale Go warnings on docket-b1n and docket-dnc.42.
- Spec: `wake::board_map` first failed on absent Board map state. Now covers all 20 targets, five filters, wheel, click, Tab/Enter, Escape and Epic map, tab switching, hidden reload, Blocked only, reset, one and two epics at 1198/658/480. `wake::board_finished_and_unassigned` checks No project, Show Done, View all to six closed children and return. Core test compares four lane counts with focused headers including live Building. Reader and divider fixtures explicitly open the tile after reselecting Board. `wake::epic_map`, graph batch and all four `pane_pulls` pass.
- Live scratch Board at both widths: `ui send graph map active`, `ui send graph focus test-2`, `ui send graph map` reported active → test-2 → active. No wire format changes.
- `RUST_TEST_THREADS=4 scripts/gate.sh` exit 0, 256 window tests passed. Tail abridged:

```
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (430 tests, 0 expectations)
Ran 10 tests in 0.267s
OK
```
