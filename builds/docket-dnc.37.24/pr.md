## Summary

Clicking **Graph** shows a dependency graph straight away. Since docket-dnc.37.8 it opened on the epic tiles in any repo with three or more epics, and clicking Graph again threw a visible graph back to the tiles.

```diff
 select Graph (repo with three or more epics)
-  show the epic map (tiles)
+  show the graph of: the epic last viewed in this repo
+                     else the first unfinished epic in map order
+                     else the first epic
 select Graph while a graph is showing
-  replace it with the epic map
+  nothing changes (same epic, same zoom and pan)
 Epic map, then Escape or Graph without choosing a tile
-  stays on the map
+  back to the graph that was showing, not refitted
```

Shared between Board and Graph: the focused epic, the map filter and the map scroll. Separate now: the Board still opens on its tiles and remembers tiles or rows for itself; the Graph opens on a graph even when the Board is on tiles. Repos with one or two epics are unchanged. Arrow buttons and mouse history are untouched (docket-7um). Spec decisions 40, 41 and 46 updated.

## Try it

After the coordinator installs this and restarts the window: click **Graph** in docket (four epics). You should see ticket nodes and arrows, no tiles. Pick another epic through **Epic map**, zoom, click **Graph** again: epic and zoom stay. **Epic map** then Escape: the same graph comes back. Switch to **Board**: still its tiles.

## Evidence

- **Before:** the new state test got Map where it expects Focus; the rendered test found no epic showing.
  **After:** `input_tests::wake::graph_first` sees both nodes and their edge on first open, and covers zoomed reselection, map and Escape, and Board and Graph round trips at 658 and 1198.
- Gate: `scripts/gate.sh` exits 0 on this branch merged with the integration branch (re-run by the coordinator). No protected file changed.

Made-up data (a five-epic test repo), offscreen captures of the Graph tab's first view:

| Before | After |
| --- | --- |
| ![before 1198](https://github.com/rpmessner/docket/blob/f49cf910438fb0c1f44ef9b0bd6c72f874fb1690/docket-dnc.37.24/before-graph-1198.png?raw=true) Wide: tiles | ![after 1198](https://github.com/rpmessner/docket/blob/f49cf910438fb0c1f44ef9b0bd6c72f874fb1690/docket-dnc.37.24/after-graph-1198.png?raw=true) Wide: nodes and an arrow, Epic map button top left |
| ![before 658](https://github.com/rpmessner/docket/blob/f49cf910438fb0c1f44ef9b0bd6c72f874fb1690/docket-dnc.37.24/before-graph-658.png?raw=true) Narrow: tiles | ![after 658](https://github.com/rpmessner/docket/blob/f49cf910438fb0c1f44ef9b0bd6c72f874fb1690/docket-dnc.37.24/after-graph-658.png?raw=true) Narrow: the same graph |

**Not verified:** the installed window on the owner's desktop.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

Changes what the Graph tab shows first and what a second click does. The Board, persistence and wire formats are unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
