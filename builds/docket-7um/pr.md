## Summary

Mouse Back and Forward now work like a browser across the whole window: every place you go is a step, Back returns to exactly the previous place, Forward redoes it, and going somewhere new after Back drops the forward steps.

Three causes of "only some navigation changes register":

```diff
 history
-  moving between the epic map and an epic's graph bypassed the visit record
-  anything under All projects was excluded from the record
-  the project picker's layer swallowed the side buttons before the window saw them
+  one rule: a change of place is a Visit and is recorded; the same place again is not
+  side buttons are handled at window level, over every pane, the drawer, the top bar and the picker
+  each visit restores its own scroll, zoom, pan, map filter and List search
```

| Navigation | Before | After |
| --- | --- | --- |
| Ticket tab, project to project, drawer document | step | step |
| Decision tab, open question | step in one project only | step, also under All projects |
| Enter or leave All projects | not a step | step |
| Epic map filter | not a step | step |
| Map to epic graph, graph to map | not its own step | step both ways |
| Previous or next epic | step, could lose the focused epic | step, with epic and camera |
| Follow a blocker in the graph | not its own step | step |
| Steps link preview | not a step | step |
| Scroll, pan, zoom, typed search | not steps | not steps; restored with their place |

With the Graph tab change (docket-dnc.37.24): opening Graph is one step; clicking Graph again on a visible graph is none; Epic map is a step; Escape from the map back to the graph is a step, so Back shows the map again. Keyboard history keys use the same record.

## Try it

After the coordinator installs this and restarts the window, with your mouse's side buttons:

1. On **Board**, click **Graph**, zoom in, click **Graph** again. Back goes straight to Board; Forward restores the graph at that zoom.
2. Click **Epic map**. Back shows the graph; Forward the map. Press Escape: the graph returns. Back shows the map again.
3. On the map choose a filter and open another epic, then click a ticket. Back over the drawer: that epic's graph, no ticket selected. Back again: the filtered map. Forward twice: the epic, then the ticket.
4. Switch project, then choose **All projects**. Back: the second project alone. Back again: the first project. Forward: the second. Click a different tab: Forward now does nothing.

## Evidence

- **Before:** three rendered tests failed: Back from a graph showed the graph instead of the map, Back stayed in All projects, and Back over the open picker did nothing.
  **After:** 26 focused tests pass, sending real back and forward mouse events with the pointer over a graph card, a ticket tile, the drawer, a decision tab, the project bar and the picker, including the Graph-first sequence above, zoom and pan, epic stepping and forward steps being dropped.
- Gate: `scripts/gate.sh` exits 0 on this branch merged with the integration branch (re-run by the coordinator). No protected file changed.
- No captures: the change is what Back and Forward do, not how a screen looks.

**Not verified:** real side buttons on the owner's desktop. The build sent the same events through rendered tests only.

## Merge Danger

**Door:** two-way

**Blast Radius:** medium

History is recorded for more kinds of navigation in every view, and each visit restores its scroll, zoom and filters. Nothing is stored on disk; no owner action is replayed by Back or Forward (existing tests for Go and Backlog actions still pass).

🤖 Generated with [Claude Code](https://claude.com/claude-code)
