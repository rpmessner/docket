## Summary

The Board gets the epic map the Graph already has. From three epics up, the Board opens on tiles with each epic's lane counts; opening a tile shows that epic's board rows at full pane width.

```text
Board
  1 or 2 epics   -> the board as today
  3 or more      -> Epic map: All | Active | Cross-blocked | Idle | Finished
    tile           name, progress, Blocked / Ready / Building / Done counts
    finished tile  name and total
    No project     one tile for tickets outside an epic
    open a tile  -> that epic's rows, with Blocked only, Show Done and View all
    Epic map or Escape -> back to the map, same filter and scroll
```

Graph and Board share one map state, so the place you are in carries across:

```diff
 crates/docket-window/src/
+├── overview.rs        # the one Map / Focus table, filters, tile grid, return position
 ├── graph/map.rs       # Graph tiles only (was: table, filters and grid too)
 └── board.rs           # Board tiles and focused rows on the same state
```

Switching Graph and Board inside a focused epic keeps the epic; on the map it keeps the filter and scroll. Needs links and Back stay on the Graph. After following a link there, the Board shows the outlined tile or the destination's rows, and switching straight back still lets you go Back.

`ui send graph map` and `graph focus` work on the Board and `ui state` reports the same fields there. Spec decision 46.

## Try it

Open the Board in a repo with three or more epics. You should see tiles grouped Active, Cross-blocked, Idle, Finished, not a long list of rows. Click a tile: only that epic's rows show; try Blocked only and Show Done. Switch to Graph: the same epic is focused. Press Escape: you are back on the map with the same filter. Click the Board tab again while on it: the map resets to All.

## Evidence

- **Before:** the Board at 20 epics was one scrolling list of every epic's rows.
  **After:** rendered tests with real clicks and keys at 1198 and 658: `wake::board_map` (20 epics, each filter, focus and return, Blocked only, Show Done and a List link inside focus), `wake::board_finished_and_unassigned`, `wake::board_after_graph_link`; the shared transition table test; the existing `wake::epic_map`, `epic_links`, `scrolled_epic_links` and `pane_pulls` pass unchanged.
- Gate: `RUST_TEST_THREADS=4 scripts/gate.sh` exits 0 on this branch merged with the integration branch at 2da1015 (re-run by the coordinator).
- No protected file changed.

Captures use made-up data.

| Before | After |
| --- | --- |
| ![before](https://github.com/rpmessner/docket/blob/79813c418d18bc50ccb612d214bc47207b6b79a8/docket-dnc.37.10/before-rail-1198.png?raw=true) 20 epics, wide: rows for every epic | ![after](https://github.com/rpmessner/docket/blob/79813c418d18bc50ccb612d214bc47207b6b79a8/docket-dnc.37.10/r2-rail-1198.png?raw=true) the map: lane counts per epic, finished epics compressed |
| ![before](https://github.com/rpmessner/docket/blob/79813c418d18bc50ccb612d214bc47207b6b79a8/docket-dnc.37.10/before-rail-658.png?raw=true) narrow | ![after](https://github.com/rpmessner/docket/blob/79813c418d18bc50ccb612d214bc47207b6b79a8/docket-dnc.37.10/r2-rail-658.png?raw=true) narrow: two columns |
| new | ![focus](https://github.com/rpmessner/docket/blob/79813c418d18bc50ccb612d214bc47207b6b79a8/docket-dnc.37.10/r2-focus-1198.png?raw=true) a focused epic: its rows, the Board filters, Epic map to return |
| new | ![focus narrow](https://github.com/rpmessner/docket/blob/79813c418d18bc50ccb612d214bc47207b6b79a8/docket-dnc.37.10/r2-focus-658.png?raw=true) focused, narrow |
| new | ![highlight](https://github.com/rpmessner/docket/blob/79813c418d18bc50ccb612d214bc47207b6b79a8/docket-dnc.37.10/r2-highlight-1198.png?raw=true) after following a Graph link: the destination tile is outlined on the Board |
| unchanged | ![two epics](https://github.com/rpmessner/docket/blob/79813c418d18bc50ccb612d214bc47207b6b79a8/docket-dnc.37.10/r2-tram-1198.png?raw=true) two epics: the board as before, no map |

**Not verified:** the coordinator read the shared state table, the spec text and the captures and re-ran the gate; it did not review every changed line of the window code.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

Changes how the Board opens in repos with three or more epics, and moves the Graph map's state into a shared module. Nothing stored changes; `ui state` and `ui send` additions are additive.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
