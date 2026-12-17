## Summary

Tickets: docket-21m

Design: Specified: the owner described the look

The owner, after connecting to work_mac from this window: "I've connected, but the layout is much different than on the local tab, i'd rather it look the same". Another machine's tab now uses Local's own layout and controls: the responsive two-pane desk with the draggable divider and Show/Hide decisions, the decision strip, Board's epic overview with the same filters and counts, lanes for one or two epics, List, Graph, Timeline and Backlog tabs, the reader in the right pane, and the coordinator, running count and build limit in Local's footer, naming the project, not a terminal address.

```diff
 far tab
-  own single-pane layout, search box and lanes on Board, coordinator card in the decision pane,
-  loose "X is local only" lines, a second header row
+  Local's desk, overview and footer, fed by the far snapshot
+  one strip: "Actions apply to NAME only." + project, freshness, Refresh
+  controls that cannot work remotely stay, disabled with the shared reason
```

Visual change: docket-21m/far-board-658: Board opens on the same epic overview as Local at 658
Visual change: docket-21m/far-board-1198: Board opens on the same epic overview as Local at 1198
Visual change: docket-21m/far-list-658: List with Local's controls at 658
Visual change: docket-21m/far-list-1198: List with Local's controls at 1198
Visual change: docket-21m/far-graph-658: Graph in Local's frame (dependency columns; map, paging and zoom disabled with a reason) at 658
Visual change: docket-21m/far-graph-1198: Graph in Local's frame (dependency columns; map, paging and zoom disabled with a reason) at 1198
Visual change: docket-21m/far-triage-658: Timeline triage rows as on Local at 658
Visual change: docket-21m/far-triage-1198: Timeline triage rows as on Local at 1198
Visual change: docket-21m/far-backlog-658: Backlog with its count, as on Local at 658
Visual change: docket-21m/far-backlog-1198: Backlog with its count, as on Local at 1198
Visual change: docket-21m/far-reader-658: ticket reader in the right pane, as on Local at 658
Visual change: docket-21m/far-reader-1198: ticket reader in the right pane, as on Local at 1198
Visual change: docket-21m/far-questions-658: Questions in the shared decision strip at 658
Visual change: docket-21m/far-questions-1198: Questions in the shared decision strip at 1198
Visual change: docket-21m/far-steps-658: Your steps in the shared decision strip at 658
Visual change: docket-21m/far-steps-1198: Your steps in the shared decision strip at 1198
Visual change: docket-21m/far-pulls-658: Pull requests card as on Local (approve disabled with a reason) at 658
Visual change: docket-21m/far-pulls-1198: Pull requests card as on Local (approve disabled with a reason) at 1198
Visual change: docket-21m/far-go-658: Work approvals with Local's controls at 658
Visual change: docket-21m/far-go-1198: Work approvals with Local's controls at 1198
Visual change: docket-21m/far-limits-658: Set build limit in Local's footer at 658
Visual change: docket-21m/far-limits-1198: Set build limit in Local's footer at 1198

## Evidence

Captured: ae26861516cef16de0510fc1a3493e22f52cee38 c42c14d6d78b75fc00e380eaa7f49b9bdd307df9

- Each change has today's far tab, the new far tab and the Local tab with the same made-up projects (the build's manifest); the bottom 50 px and Board crops match Local pixel for pixel apart from the one far strip.
- Remaining differences from Local, each with its reason: Inbox and Answered have no remote feed; pull approval from here is disabled; Keep in Backlog is not available remotely; Graph shows dependency columns, not the interactive map; no checkout menus or batch actions.
- `scripts/gate.sh` exited 0 on the merged head (624 window tests).

## Merge Danger

**Door:** two-way

**Blast Radius:** another machine's tab

🤖 Generated with [Claude Code](https://claude.com/claude-code)
