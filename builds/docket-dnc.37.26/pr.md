## Summary

Choosing **All projects** now changes both panes (owner decision docket-q-1c15d65e5d64f316). Before, it widened Questions and Pull requests only, and the ticket views kept showing one project without saying which.

```text
All projects chosen
  Board     one section per project: its lanes, or its epic tiles from three epics up
  List      one list, section header per project (count), rows under it
  Timeline  one shared date scale, rows grouped by project
  Backlog   one scroll, grouped by project
  Graph     epic tiles grouped by project; choosing a tile opens that epic's graph
  a project with nothing to show in a view is left out of that view
one project chosen -> that project's saved view comes back, as before
```

```diff
 crates/docket-window/src/
 ├── scope.rs      # Shell::ticket_repos: the checkouts in scope, in picker order
+│                 # the scope machine parks and restores the ticket views along with the decisions
 ├── board.rs, list/, timeline/, graph/map.rs   # each view iterates project groups
 └── history.rs    # a visit remembers the ticket's own checkout, separately from the decision's
```

An action on a ticket (Mark go, Backlog, close, open) acts in that ticket's own repo, whichever project the picker names. The right pane is unchanged. Spec decision 44 updated.

## Try it

After the coordinator installs this and restarts the window: pick a project, open **List**, then choose **All projects**. Board, List, Timeline and Backlog each show a heading and count per project; the Timeline shares one date scale. **Graph starts on epic tiles here**, grouped by project, because a dependency graph belongs to one epic: pick a tile, and Epic map returns. Choose the original project again: its List comes back.

## Evidence

- **Before:** the rendered List under All projects had no section for a second project.
  **After:** `grouped_finders` checks section order, scrolling to the third List group, Graph drill-down, Back and Forward, and restoring a project's saved Board, at 658 and 1198; `grouped_board_mixes_lanes_and_epic_tiles` checks the three-epic threshold; two tests mark Go on a ticket in a project other than the picker's and confirm the write lands in that ticket's repo.
- Gate: `scripts/gate.sh` exits 0 on this branch, which already contains the integration branch (re-run by the coordinator). No protected file changed.

Made-up data (three scratch projects), offscreen captures:

| Before | After |
| --- | --- |
| ![before board](https://github.com/rpmessner/docket/blob/874a11ca7d3e6cab20812953df88c987c3a79592/docket-dnc.37.26/before-658-board.png?raw=true) Board under All projects: one project only | ![after board](https://github.com/rpmessner/docket/blob/874a11ca7d3e6cab20812953df88c987c3a79592/docket-dnc.37.26/after-1198-board.png?raw=true) Board: a section per project |
| ![before list](https://github.com/rpmessner/docket/blob/874a11ca7d3e6cab20812953df88c987c3a79592/docket-dnc.37.26/before-658-list.png?raw=true) List: one project only | ![after list](https://github.com/rpmessner/docket/blob/874a11ca7d3e6cab20812953df88c987c3a79592/docket-dnc.37.26/after-1198-list.png?raw=true) List: headers with counts |
| new | ![after timeline](https://github.com/rpmessner/docket/blob/874a11ca7d3e6cab20812953df88c987c3a79592/docket-dnc.37.26/after-658-timeline.png?raw=true) Timeline, narrow: one scale, grouped rows |
| new | ![after graph](https://github.com/rpmessner/docket/blob/874a11ca7d3e6cab20812953df88c987c3a79592/docket-dnc.37.26/after-1198-graph.png?raw=true) Graph: epic tiles grouped by project |
| new | ![after backlog](https://github.com/rpmessner/docket/blob/874a11ca7d3e6cab20812953df88c987c3a79592/docket-dnc.37.26/after-1198-backlog.png?raw=true) Backlog grouped |

**Not verified:** the installed window with the owner's six real projects; speed with large projects was not measured.

## Merge Danger

**Door:** two-way

**Blast Radius:** medium

Every ticket view gains a grouped mode, and ticket actions now carry their own checkout path instead of the selected project's. A mistake there would write to the wrong repo; the two write tests and the history tests cover it. No file, wire or config format changes.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
